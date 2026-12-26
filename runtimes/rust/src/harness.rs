use std::{error::Error, fmt::Display, io::Write};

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

    /// Function to serialise SNBT into a string, returning the resulting string.
    // Using a return value here, because doing so allows
    // us to account for preallocation in benchmarks.
    fn serialise_snbt(&mut self, _input: &Self::SnbtOutput) -> Result<String> {
        bail!(FeatureNotSupported("SNBT serialisation"))
    }

    fn test(&mut self, snbt: &str, nbt: &[u8]) {
        let parsed_snbt = self.parse_snbt(snbt);
        let snbt_parse_unsupported = parsed_snbt
            .as_ref()
            .is_err_and(|e| e.downcast_ref::<FeatureNotSupported>().is_some());
        let snbt_canonical = if snbt_parse_unsupported {
            "not_supported"
        } else if parsed_snbt.as_ref().is_ok_and(|parsed_snbt| {
            self.serialise_snbt(parsed_snbt)
                .is_ok_and(|serialized| serialized == snbt)
        }) {
            "pass"
        } else {
            "fail"
        };

        let parsed_nbt = self.parse_nbt(nbt);
        eprintln!("NBT parse successful: {}", parsed_nbt.is_ok());
        let nbt_parse_unsupported = parsed_nbt
            .as_ref()
            .is_err_and(|e| e.downcast_ref::<FeatureNotSupported>().is_some());
        let nbt_roundtrip = if nbt_parse_unsupported {
            "not_supported"
        } else {
            match parsed_nbt.as_ref().ok().as_ref().and_then(|parsed_nbt| {
                let mut buf = Vec::new();
                self.serialise_nbt(&mut buf, parsed_nbt).ok()?;
                Some(buf)
            }) {
                Some(buf) if nbt == buf => "pass",
                _ => "fail",
            }
        };

        let nbt_snbt_match = if snbt_parse_unsupported || nbt_parse_unsupported {
            "not_supported"
        } else if parsed_nbt.as_ref().is_ok_and(|parsed_nbt| {
            parsed_snbt
                .as_ref()
                .is_ok_and(|parsed_snbt| parsed_nbt == parsed_snbt)
        }) {
            "pass"
        } else {
            "fail"
        };

        let snbt_output_valid = "not_supported";

        println!(
            "nbt_roundtrip={nbt_roundtrip},snbt_canonical={snbt_canonical},snbt_output_valid={snbt_output_valid},nbt_snbt_match={nbt_snbt_match}"
        )
    }
}
