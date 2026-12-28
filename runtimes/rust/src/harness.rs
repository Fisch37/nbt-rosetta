use std::{error::Error, fmt::Display, io::{Write, stdout}, panic::panic_any};

use crate::Result;

use anyhow::bail;
use version_compare::Version;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeatureNotSupported(&'static str);
impl Display for FeatureNotSupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Harness feature \"{}\"is not supported", self.0)
    }
}
impl Error for FeatureNotSupported {}

/// This is the testing and benchmarking harness
/// used to unify the API of the different parsers.
pub trait Harness {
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
    fn parse_nbt(&mut self, _input: &[u8]) -> Result<Self::NbtOutput> {
        bail!(FeatureNotSupported("NBT parsing"))
    }

    /// Function to parse SNBT data.
    fn parse_snbt(&mut self, _input: &str) -> Result<Self::SnbtOutput> {
        bail!(FeatureNotSupported("SNBT parsing"))
    }

    /// Function to serialise NBT into target.
    fn serialise_nbt(&mut self, _target: &mut impl Write, _input: &Self::NbtOutput) -> Result<()> {
        bail!(FeatureNotSupported("NBT parsing"))
    }

    /// Function to serialise NBT into an SNBT string, returning the resulting string.
    // Using a return value here, because doing so allows
    // us to account for preallocation in benchmarks.
    fn serialise_nbt_to_snbt(&mut self, _input: &Self::NbtOutput) -> Result<String> {
        bail!(FeatureNotSupported("SNBT serialisation from NBT"))
    }

    // TODO: This is currently unused in the runtime.
    // (because the function above it is the one actually used)
    // This means we don't account for SNBT serialisation in libraries which use
    // different types for NBT vs SNBT.

    /// Function to serialise SNBT into a string, returning the resulting string.
    // Using a return value here, because doing so allows
    // us to account for preallocation in benchmarks.
    fn serialise_snbt(&mut self, _input: &Self::SnbtOutput) -> Result<String> {
        bail!(FeatureNotSupported("SNBT serialisation"))
    }

    fn execute(&mut self, snbt: &str, nbt: &[u8]) {
        let error_is_unsupported = |e: &anyhow::Error| e.downcast_ref::<FeatureNotSupported>().is_some();
        
        let parsed_snbt = self.parse_snbt(snbt);
        let snbt_parse_unsupported = parsed_snbt
            .as_ref()
            .is_err_and(error_is_unsupported);

        let parsed_nbt = self.parse_nbt(nbt);
        eprintln!("NBT parse successful: {}", parsed_nbt.is_ok());
        let nbt_parse_unsupported = parsed_nbt
            .as_ref()
            .is_err_and(error_is_unsupported);

        let nbt_snbt_match = if snbt_parse_unsupported || nbt_parse_unsupported {
            None
        } else if parsed_nbt.as_ref().is_ok_and(|parsed_nbt| {
            parsed_snbt
                .as_ref()
                .is_ok_and(|parsed_snbt| parsed_nbt == parsed_snbt)
        }) {
            Some(true)
        } else {
            Some(false)
        };
        
        let mut stdout = stdout().lock();
        macro_rules! write_out {
            ($data:expr) => {
                stdout.write_all($data).unwrap()
            };
        }
        macro_rules! write_out_slice {
            ($slice:expr) => {{
                let data = $slice;
                let len_bytes = i64::try_from(data.len())
                    .expect("slice must be smaller than i64::MAX")
                    .to_le_bytes();
                write_out!(&len_bytes);
                write_out!(data);
            }}
        }

        // NBT Data
        write_out!(&[0x01]);
        let nbt_serialise_result = match parsed_nbt.as_ref() {
            Ok(nbt) => {
                let mut output = Vec::new();
                if let Err(e) = self.serialise_nbt(&mut output, nbt) {
                    if error_is_unsupported(&e) {
                        None
                    } else {
                        panic_any(e)
                    }
                } else {
                    Some(output)
                }
            },
            Err(e) if error_is_unsupported(e) => None,
            Err(e) => panic!("{e}")
        };
        match nbt_serialise_result {
            None => write_out_slice!(&[]),
            Some(x) => {
                write_out_slice!(&x)
            }
        }

        write_out!(&[0x02]);
        let snbt_serialise_result = match parsed_nbt.as_ref() {
            Ok(nbt) => {
                self.serialise_nbt_to_snbt(nbt)
                    // Ensuring code can only progress if the error is an unsupported error
                    .inspect_err(|e| if !error_is_unsupported(e) { panic!("{e}") })
                    // unsupported should become None, so this works as planned
                    .ok()
            },
            Err(e) if error_is_unsupported(e) => None,
            Err(e) => panic!("{e}")
        };
        match snbt_serialise_result {
            None => write_out_slice!(&[]),
            Some(s) => {
                write_out_slice!(s.as_bytes())
            }
        }

        write_out!(&[0x03]);
        match nbt_snbt_match {
            None => write_out_slice!(&[]),
            Some(x) => {
                write_out_slice!(
                    if x { &[0xff] }
                    else { &[0x00] }
                )
            }
        }
        stdout.flush().unwrap();
    }
}
