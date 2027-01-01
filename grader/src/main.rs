#![doc = include_str!("../README.md")]

use std::{
    borrow::Cow,
    collections::HashMap,
    error::Error,
    ffi::OsString,
    process::ExitCode,
    sync::{Mutex, mpsc::channel},
    thread,
};

use derive_more::{Display, Error};
use rayon::prelude::*;

use crate::{
    runtime_exec::{Runtime, TestRunError},
    scoring::{TestRun, TestScore},
    tests::TestGroup,
    utils::{ParallelIteratorExtension, StrFormatHelper},
    validator::{Nbtcp, Validator},
};

mod communication;
mod runtime_exec;
mod scoring;
mod tests;
mod utils;
mod validator;

pub type SmartStringEager = smartstring::SmartString<smartstring::Compact>;
type BoxedSSError = Box<dyn std::error::Error + Send + Sync>;

#[derive(Debug, Display, Error)]
#[display("Irrecoverable error while executing runtime {runtime:?}: {cause}")]
struct RuntimeExecutionError {
    runtime: OsString,
    cause: BoxedSSError,
}
#[derive(Debug, Display, Error)]
#[display("Error while testing library: {library:?} on test {test:?}: {cause}")]
struct LibraryExecutionError {
    library: SmartStringEager,
    test: Option<(SmartStringEager, Option<OsString>)>,
    cause: BoxedSSError,
}
#[derive(Debug, Display, Error)]
#[error(ignore)]
struct SimpleError(Cow<'static, str>);
impl<T> From<T> for SimpleError
where
    T: Into<Cow<'static, str>>,
{
    fn from(value: T) -> Self {
        value.into().into()
    }
}

type LibraryResult = Result<TestRun, Vec<LibraryExecutionError>>;
type ForEachRuntimeResult = Result<Vec<LibraryResult>, RuntimeExecutionError>;

/// Welcome to the hall of pain!
/// This function issues all tests passed to it
/// for all libraries available through the given runtime
/// (in parallel) and collects the results.
///
/// As the function itself is (currently)
/// 120 glorious lines of code, I recommend opening a version
/// of this docstring to the side of the actual function.
/// That way you can refer to the explanation as the function
/// happens.
///
/// It combines these results into [`TestRun`]s,
/// which are all test results for a single library.
///
///
/// Since for (alleged) efficiency reasons the actual
/// processing is not done per-library, a separate
/// collector thread is used that receives data from
/// the rayon-based thread pool via an mpsc [`channel`].
///
/// This producer sorts the individual test results by
/// library in a [`HashMap`]. Since a test may fail
/// for various reasons, the map actually stores a [`Result`]
/// containing the aforementioned [`TestRun`] and a [`Vec`]
/// of all the errors that occured while executing
/// the tests for that specific library.
/// These are always [`LibraryExecutionError`]s,
/// which hold information about the library and test
/// being run for a given error.
///
/// Since data can arrive in any order and we never
/// want to produce partial test results (see the module-
/// level documentation), whenever an error appears,
/// we throw away all results for the library, if there
/// happen to have been any.
///
/// ## The data gathering
/// The data gathering is done in stages.
/// After producing an iterator over all combinations
/// of libraries test groups,
/// we start execution of all test versions for a single
/// group-library combination.
/// This creates new process handles for each of those tests.
/// It also means that there are at most as many processes
/// at one time as there are rayon threads, multiplied
/// by the maximum number of versions per test.
fn for_each_runtime<V: Validator + ?Sized>(
    runtime: &Runtime,
    tests: &[TestGroup],
    validator: &V,
) -> ForEachRuntimeResult
where
    V: Sync,
    V::Error: Error + Send + Sync + 'static,
{
    // TODO: TestRunError has become untenable since introducing the generic V
    //  It is likely best to replace the error structs in this project with anyhow.
    let libraries = runtime
        .list_libraries()
        .map_err(|e: TestRunError<V::Error>| RuntimeExecutionError {
            runtime: runtime.identifier().to_owned(),
            cause: e.into(),
        })?;

    println!("Libraries: {}", libraries.len());

    let (sender, receiver) = channel::<Result<_, LibraryExecutionError>>();
    let library_count = libraries.len();
    let output_processor = thread::spawn(move || {
        let mut map: HashMap<_, Result<TestRun, Vec<_>>> = HashMap::with_capacity(library_count);
        for test_group_result in receiver {
            let (library, result) = match test_group_result {
                Ok((library, group_id, score)) => (library, Ok((group_id, score))),
                Err(e) => (e.library.clone(), Err(e)),
            };
            let run = match map.get_mut(&library) {
                Some(x) => x,
                None => {
                    map.insert(library.clone(), Ok(TestRun::empty(library.clone())));
                    // Why is there no function that returns a reference to the previously
                    // inserted value?
                    map.get_mut(&library)
                        .expect("TestRun of library must exist after insertion")
                }
            };
            match (run, result) {
                (Ok(run), Ok((test_group, score))) => run.add_score(test_group, score),
                (run @ Ok(_), Err(e)) => *run = Err(vec![e]),
                (Err(previous_errors), Err(new_error)) => previous_errors.push(new_error),
                // Don't care about successful results if we've failed already
                (Err(_), Ok(_)) => {}
            }
        }
        map.into_values().collect()
    });

    libraries
        .iter()
        .flat_map(|l| tests.iter().map(move |t| (l, t)))
        .par_bridge()
        .map(|(library, test_group)| {
            // Test all versions in this group and collect the result into
            // a TestScore instance.

            // The combined score for this test group.
            // Making a lock around this because I didn't find a way out of parallel hells.
            let score = Mutex::new(TestScore::default());
            let mut version_handles = Vec::with_capacity(test_group.tests.len());
            for (version_id, test) in &test_group.tests {
                macro_rules! error_mapper {
                    () => {
                        |e| LibraryExecutionError {
                            library: library.clone(),
                            test: Some((test_group.group_id.clone(), Some((&version_id).into()))),
                            cause: e.into(),
                        }
                    };
                }
                let version_id: SmartStringEager = version_id
                    .to_str()
                    .ok_or_else(|| LibraryExecutionError {
                        library: library.clone(),
                        test: Some((test_group.group_id.clone(), Some((&version_id).into()))),
                        cause: SimpleError::from(
                            "Test Version ID cannot be interpreted as a utf8 string",
                        )
                        .into(),
                    })?
                    .into();
                version_handles.push((
                    version_id,
                    runtime
                        .test_runtime(library, test)
                        .map_err(error_mapper!())?,
                ));
            }
            // Get all the results and collect them into "score".
            version_handles
                .into_iter()
                .par_bridge()
                .try_for_each(|(version_id, test)| {
                    macro_rules! error_mapper {
                        () => {
                            |e| LibraryExecutionError {
                                library: library.clone(),
                                test: Some((
                                    test_group.group_id.clone(),
                                    Some((&version_id).into()),
                                )),
                                cause: BoxedSSError::from(e),
                            }
                        };
                    }
                    // add the result of this test version to the group results.
                    let individual_score = test.result(validator).map_err(error_mapper!())?;
                    score
                        .lock()
                        .map_err(|_| error_mapper!()(SimpleError::from("Mutex is poisoned")))?
                        .add_score(version_id, individual_score);
                    Ok(())
                })?;
            // Present the results for this test group and pass them on to the sender
            Ok((
                // Star Wars: The Clone Wars
                library.clone(),
                test_group.group_id.clone(),
                score.into_inner().map_err(|e| LibraryExecutionError {
                    library: library.clone(),
                    test: Some((test_group.group_id.clone(), None)),
                    cause: e.into(),
                })?,
            ))
        })
        .for_each(|x| {
            sender
                .clone()
                .send(x)
                .expect("Collector thread must live at least as long as the senders")
        });
    drop(sender);
    output_processor
        .join()
        .map_err(|e| std::panic::panic_any(e))
}

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let runtimes = Runtime::discover()?;
    let tests = TestGroup::discover()?
        .into_iter()
        .filter(|x| !x.tests.is_empty())
        .collect::<Vec<_>>();
    let nbtcp = Nbtcp::create_new()?;

    println!(
        "Running {} tests across {} runtimes",
        tests.len(),
        runtimes.len()
    );

    runtimes
        .iter()
        .par_bridge()
        .map(|runtime| for_each_runtime(runtime, &tests, &nbtcp))
        .for_each_linear(|runtime_result| {
            match runtime_result {
                Ok(mut res) => {
                    // Using owned keys here because rustc is currently not smart enough to merge the lifetimes of two different borrows
                    // if they are both sub-lifetimes of the same higher-order lifetime that would be valid in that context.
                    // (TL;DR rustc doesn't realise that result.id.as_str() and e.[...].library.as_str() are both valid for the lifetime of res,
                    //  which would be enough to make the closure valid in that context)
                    res.sort_by_cached_key(|library_res| match library_res {
                        Ok(result) => result.id.clone(),
                        Err(e) => e
                            .first()
                            .expect("Error reports must always contain an error")
                            .library
                            .clone(),
                    });
                    for library_res in res {
                        match library_res {
                            Ok(test_results) => {
                                println!("Test results for {}:", test_results.id);
                                for (test, results) in test_results.by_test() {
                                    println!("  for {test}:");
                                    let single_test_total = results.get_total();
                                    for (criterium, grade) in single_test_total.get_grades() {
                                        println!(
                                            "    {criterium}: {}",
                                            grade.expect("Successful tests must be fully graded")
                                        );
                                    }
                                    if !single_test_total.get_error_report().is_empty() {
                                        println!("  (Errors)");
                                        println!(
                                            "{}",
                                            single_test_total.get_error_report().clone_indented(2)
                                        )
                                    }
                                    // TODO: For higher verbosity there should be a listing of each version's score.
                                }

                                for (version, score) in test_results.by_versions() {
                                    println!("  {version}:");
                                    for (criterium, grade) in score.get_grades() {
                                        if let Some(grade) = grade {
                                            println!("    {criterium}: {grade}")
                                        }
                                    }
                                }
                            }
                            Err(errors) => {
                                if errors.len() == 1 {
                                    println!("{}", errors[0])
                                } else {
                                    println!(
                                        "Multiple errors occured while executing library {}:",
                                        errors[0].library
                                    );
                                    for (i, e) in errors.iter().enumerate() {
                                        println!("{}. {e}", i + 1)
                                    }
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    println!("{e}")
                }
            }
            println!()
        });

    Ok(ExitCode::SUCCESS)
}
