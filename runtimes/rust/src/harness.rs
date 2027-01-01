use std::{
    any::Any,
    error::Error,
    fmt::Display,
    io::{Write, stdout},
    panic::RefUnwindSafe,
};

use crate::Result;

use anyhow::{anyhow, bail};
use version_compare::Version;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeatureNotSupported(&'static str);
impl FeatureNotSupported {
    pub fn is(error: &crate::Error) -> bool {
        error.downcast_ref::<Self>().is_some()
    }
}
impl Display for FeatureNotSupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Harness feature \"{}\"is not supported", self.0)
    }
}
impl Error for FeatureNotSupported {}

const REPORT_STATUS_OK: u8 = 0x00;
const REPORT_STATUS_NOT_SUPPORTED: u8 = 0x01;
const REPORT_STATUS_ERROR: u8 = 0x80;

/// This is the testing and benchmarking harness
/// used to unify the API of the different parsers.
pub trait Harness: RefUnwindSafe
where
    Self::NbtOutput: RefUnwindSafe,
    Self::SnbtOutput: RefUnwindSafe,
{
    type NbtOutput: PartialEq<Self::SnbtOutput>;
    type SnbtOutput: PartialEq<Self::NbtOutput>;
    const NAME: &str;

    /// Construct a new harness for the given version id.
    ///
    /// It is not strictly necessary to use the version id,
    /// but libraries that feature multi-version support
    /// should utilise it.
    /// The version id is in the standard Minecraft
    /// version string format.
    /// (e.g. 1.12.2, 24w14a, 26.4-snapshot-6, etc.)
    fn new(version: Version) -> Self
    where
        Self: Sized;

    /// Function to parse uncompressed NBT data.
    fn parse_nbt(&self, _input: &[u8]) -> Result<Self::NbtOutput> {
        bail!(FeatureNotSupported("NBT parsing"))
    }

    /// Function to parse SNBT data.
    fn parse_snbt(&self, _input: &str) -> Result<Self::SnbtOutput> {
        bail!(FeatureNotSupported("SNBT parsing"))
    }

    /// Function to serialise NBT into target.
    fn serialise_nbt(&self, _target: &mut impl Write, _input: &Self::NbtOutput) -> Result<()> {
        bail!(FeatureNotSupported("NBT parsing"))
    }

    /// Function to serialise NBT into an SNBT string, returning the resulting string.
    // Using a return value here, because doing so allows
    // us to account for preallocation in benchmarks.
    fn serialise_nbt_to_snbt(&self, _input: &Self::NbtOutput) -> Result<String> {
        bail!(FeatureNotSupported("SNBT serialisation from NBT"))
    }

    // TODO: This is currently unused in the runtime.
    // (because the function above it is the one actually used)
    // This means we don't account for SNBT serialisation in libraries which use
    // different types for NBT vs SNBT.

    /// Function to serialise SNBT into a string, returning the resulting string.
    // Using a return value here, because doing so allows
    // us to account for preallocation in benchmarks.
    fn serialise_snbt(&self, _input: &Self::SnbtOutput) -> Result<String> {
        bail!(FeatureNotSupported("SNBT serialisation"))
    }

    fn execute(&self, snbt: &str, nbt: &[u8]) {
        let format_panic = |p: Box<dyn Any + Send>| {
            if let Some(e) = p.downcast_ref::<String>() {
                return anyhow!("Library {} panicked: {e}", Self::NAME);
            }
            if let Some(e) = p.downcast_ref::<&str>() {
                return anyhow!("Library {} panicked: {e}", Self::NAME);
            }
            // Since Any::downcast_ref requires T to be sized (implicitly),
            // there is no way to handle all Displayable panics.
            // This is sad, but can't really be solved.
            // String and &str are typically the result of panics though.
            anyhow!("Library {} panicked with unprintable payload", Self::NAME)
        };
        /// Call an API feature of the harness safely,
        /// guaranteeing that the callee does not panic
        macro_rules! call_api {
            ($($call_expr:tt)+) => {
                match std::panic::catch_unwind(|| $($call_expr)+) {
                    Ok(Ok(x)) => Ok(x),
                    Ok(Err(e)) => Err(e),
                    Err(e) => Err(format_panic(e))
                }
            };
        }
        let mut stdout = stdout().lock();
        let mut errors = String::new();
        let mut add_error = |e: &crate::Error| {
            errors.push_str(&e.to_string());
            errors.push('\n');
        };
        macro_rules! write_report {
            ($type:expr, $res:expr) => {
                write_report!($type, $res, |x| x)
            };
            ($type:expr, $res:expr, $mapper:expr) => {{
                let res = $res;
                let status = match &res {
                    Ok(_) => REPORT_STATUS_OK,
                    Err(e) => {
                        if FeatureNotSupported::is(e) {
                            REPORT_STATUS_NOT_SUPPORTED
                        } else {
                            add_error(e);
                            REPORT_STATUS_ERROR
                        }
                    }
                };
                write_segment(
                    &mut stdout,
                    $type,
                    status,
                    res.as_ref().ok().map_or(&[], $mapper),
                );
            }};
        }

        let parsed_snbt = call_api!(self.parse_snbt(snbt)).inspect_err(&mut add_error);
        let parsed_nbt = call_api!(self.parse_nbt(nbt)).inspect_err(&mut add_error);
        eprintln!("NBT parse successful: {}", parsed_nbt.is_ok());

        let nbt_snbt_match = match (&parsed_snbt, &parsed_nbt) {
            (Ok(a), Ok(b)) => call_api!(Ok(a == b)),
            (Err(e), _) | (_, Err(e)) if FeatureNotSupported::is(e) => {
                Err(anyhow!(FeatureNotSupported("Cannot compare snbt and nbt because one or both are unsupported")))
            },
            (_, _) => Err(anyhow!(
                "Cannot compare snbt and nbt because one or both failed"
            )),
        };

        // NBT Data
        let nbt_serialise_result = parsed_nbt
            .as_ref()
            .map_err(|e| {
                preserve_not_supported(e, || {
                    anyhow!("Serialisation cannot succeed, because deserialisation failed")
                })
            })
            .and_then(|nbt| {
                call_api!({
                    let mut out = Vec::new();
                    self.serialise_nbt(&mut out, nbt).map(|_| out)
                })
            });
        write_report!(0x01, nbt_serialise_result);

        // SNBT data
        let snbt_serialise_result = parsed_nbt
            .as_ref()
            .map_err(|e| {
                preserve_not_supported(e, || {
                    anyhow!("SNBT serialisation cannot succeed, because NBT deserialisation failed")
                })
            })
            .and_then(|nbt| call_api!(self.serialise_nbt_to_snbt(nbt)));
        write_report!(0x02, snbt_serialise_result, |x| x.as_bytes());

        // NBT SNBT structural equivalence
        write_report!(
            0x03,
            nbt_snbt_match.map(|x| if x { [0xffu8] } else { [0x00] })
        );

        // Library errors
        // i wanted to drop(add_error) here to resolve a mut & immut borrow, but apparently you can just _do_ that??
        write_segment(&mut stdout, 0x04, REPORT_STATUS_OK, errors.as_bytes());

        stdout.flush().unwrap();
    }
}

fn preserve_not_supported(
    e: &crate::Error,
    constructor: impl FnOnce() -> crate::Error,
) -> crate::Error {
    if let Some(f) = e.downcast_ref::<FeatureNotSupported>() {
        anyhow!(*f)
    } else {
        constructor()
    }
}

fn write_segment(dest: &mut impl Write, segment_type: u8, status: u8, data: &[u8]) {
    macro_rules! write_out {
        ($data:expr) => {
            dest.write_all($data).unwrap()
        };
    }
    write_out!(&[segment_type, status]);
    let len_bytes = i64::try_from(data.len())
        .expect("slice must be smaller than i64::MAX")
        .to_le_bytes();
    write_out!(&len_bytes);
    write_out!(data);
}
