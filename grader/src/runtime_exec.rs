//! Responsible for the API to call a runtime with some task

use std::ffi::OsStr;
use std::fs::File;
use std::io::{BufReader, Error as IoError, Read, Result as IoResult};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};

use derive_more::{Display, Error, From};

use crate::SmartStringEager;
use crate::communication::{ParseError, RuntimeOutput, Segment};
use crate::scoring::{Grade, IndividualScore, TestCriterium};
use crate::tests::Test;
use crate::utils::read_unless_eof;
use crate::validator::Validator;

const RUNTIME_DIR: &str = "runtimes";
const RUNTIME_EXECUTABLE_PATH: &str = "runtime_exec";

#[derive(Debug, From, Display, Error)]
pub enum TestRunError<ValidationError> {
    #[display("I/O error: {_0}")]
    Io(IoError),
    #[display("Parse error: {_0}")]
    Parse(ParseError),
    #[display("Test crashed with status: {_0}")]
    Crash(#[error(ignore)] ExitStatus),
    #[display("Runtime failed reporting its errors")]
    RuntimeErrorReportFailed,
    #[from(ignore)]
    #[display("Validator error: {_0}")]
    ValidationError(ValidationError),
}

pub struct Runtime {
    pub executable: PathBuf,
}
impl Runtime {
    pub fn discover() -> IoResult<Vec<Runtime>> {
        let mut out = vec![];
        for runtime_dir in Path::new(RUNTIME_DIR).read_dir()? {
            let runtime_dir = runtime_dir?;
            if !runtime_dir.file_type()?.is_dir() {
                continue;
            }
            out.push(Self {
                executable: {
                    let mut path = runtime_dir.path().canonicalize()?;
                    path.push(RUNTIME_EXECUTABLE_PATH);
                    path
                },
            });
        }
        Ok(out)
    }

    /// The identifier of a runtime. Should, but may not be unique.
    pub fn identifier(&self) -> &OsStr {
        self.executable
            .parent()
            .expect("executable path must not be at root")
            .file_name()
            .expect("Runtime path must be canonical")
    }

    fn empty_command(&self) -> Command {
        Command::new(&self.executable)
    }

    pub fn list_libraries<VE>(&self) -> Result<Vec<SmartStringEager>, TestRunError<VE>> {
        let mut command = self
            .empty_command()
            .arg("list_libs")
            .stdout(Stdio::piped())
            // .stderr(Stdio::null())
            .spawn()?;
        let mut stdout = command.stdout.take().unwrap();
        match command.wait()? {
            e if !e.success() => return Err(TestRunError::Crash(e)),
            _ => {}
        }

        let mut s = String::new();
        stdout.read_to_string(&mut s)?;
        Ok(s.lines().map(SmartStringEager::from).collect())
    }

    pub fn test_runtime(&self, library: &str, test: &Test) -> IoResult<TestHandle> {
        self.empty_command()
            .arg("test")
            .arg(library)
            .arg(&test.nbt_file)
            .arg(&test.snbt_file)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map(|process| TestHandle {
                process,
                nbt_file: test.nbt_file.clone(),
                snbt_file: test.snbt_file.clone(),
            })
    }
}

pub struct TestHandle {
    process: Child,
    nbt_file: PathBuf,
    snbt_file: PathBuf,
}
impl TestHandle {
    pub fn result<V: Validator + ?Sized>(
        self,
        validator: &V,
    ) -> Result<IndividualScore, TestRunError<V::Error>> {
        let output = self.process.wait_with_output()?;
        if !output.status.success() {
            return Err(TestRunError::Crash(output.status));
        }
        let result = RuntimeOutput::parse_test_result_output(&output.stdout)?;
        let mut score = IndividualScore::default();

        // We could add this as a method to Segment,
        // but given its highly specific nature,
        // the code will be more readable if we leave it here
        macro_rules! grade_completion {
            ($var:ident @ $segment:expr => $processing:expr) => {
                match $segment {
                    Segment::Ok($var) => $processing,
                    Segment::Error => Grade::Fail,
                    Segment::NotSupported => Grade::NotSupported,
                }
            };
        }
        score.mark_criterium(
            TestCriterium::NbtRoundtrip,
            grade_completion!(
                data @ &result.nbt_data => Self::compare_nbt_output(&self.nbt_file, data)?
            ),
        );
        // TODO: SnbtCanonical must either be overhauled or replaced by another criterium
        score.mark_criterium(TestCriterium::SnbtCanonical, Grade::NotSupported);
        score.mark_criterium(
            TestCriterium::SnbtOutputMatches,
            grade_completion!(
                data @ &result.snbt_data => {
                    Self::compare_nbt_output(
                        &self.nbt_file,
                        &validator
                            .snbt_to_nbt(data)
                            .map_err(TestRunError::ValidationError)?,
                    )?
                }
            ),
        );
        score.mark_criterium(
            TestCriterium::NbtSnbtMatch,
            grade_completion!(
                x @ &result.structurally_equivalent => {
                    if *x {
                        Grade::Pass
                    } else {
                        Grade::Fail
                    }
                }
            ),
        );
        score.set_error_report(match result.errors {
            Segment::Ok(x) => x.into(),
            Segment::NotSupported => {
                panic!("Runtimes set error as unsupported, which is forbidden!")
            }
            Segment::Error => return Err(TestRunError::RuntimeErrorReportFailed),
        });
        Ok(score)
    }

    fn compare_nbt_output<VE>(nbt_file: &Path, tester: &[u8]) -> Result<Grade, TestRunError<VE>> {
        let reader = BufReader::new(File::open(nbt_file)?);
        Ok(if are_readers_equal::<_, _, 4096>(reader, tester)? {
            Grade::Pass
        } else {
            Grade::Fail
        })
    }
}

fn are_readers_equal<R1: Read, R2: Read, const BUF_SIZE: usize>(
    mut a: R1,
    mut b: R2,
) -> IoResult<bool> {
    let mut a_buf = Box::new([0u8; BUF_SIZE]);
    let mut b_buf = Box::new([0u8; BUF_SIZE]);

    Ok(loop {
        let a_read = read_unless_eof(&mut a, &mut *a_buf)?;
        let b_read = read_unless_eof(&mut b, &mut *b_buf)?;
        if a_read != b_read {
            break false;
        } else if a_read == 0 {
            break true;
        }
        let a_segment = &a_buf[..a_read];
        let b_segment = &b_buf[..b_read];
        if *a_segment == *b_segment {
            break false;
        }
    })
}
