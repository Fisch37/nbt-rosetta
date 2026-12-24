use std::{error::Error, fmt::Display, io::Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeatureNotSupported(&'static str);
impl Display for FeatureNotSupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Harness feature \"{}\"is not supported", self.0)
    }
}
impl Error for FeatureNotSupported {}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// This is the testing and benchmarking harness
/// used to unify the API of the different parsers.
pub trait Harness {
    type NbtOutput: PartialEq<Self::SnbtOutput>;
    type SnbtOutput: PartialEq<Self::NbtOutput>;

    /// Construct a new harness for the given version id.
    ///
    /// It is not strictly necessary to use the version id,
    /// but libraries that feature multi-version support
    /// should utilise it.
    /// The version id is in the standard Minecraft
    /// version string format.
    /// (e.g. 1.12.2, 24w14a, 26.4-snapshot-6, etc.)
    fn new(version_id: &str) -> Self
    where
        Self: Sized;

    /// Function to parse uncompressed NBT data.
    fn parse_nbt(&mut self, _input: &[u8]) -> Result<Self::NbtOutput> {
        Err(Box::new(FeatureNotSupported("NBT parsing")))
    }

    /// Function to parse SNBT data.
    fn parse_snbt(&mut self, _input: &str) -> Result<Self::SnbtOutput> {
        Err(Box::new(FeatureNotSupported("SNBT parsing")))
    }

    /// Function to serialise NBT into target.
    fn serialise_nbt(&mut self, _target: &impl Write, _input: &Self::NbtOutput) -> Result<()> {
        Err(Box::new(FeatureNotSupported("NBT parsing")))
    }

    /// Function to serialise SNBT into a string, returning the resulting string.
    // Using a return value here, because doing so allows
    // us to account for preallocation in benchmarks.
    fn serialise_snbt(&mut self, _input: &Self::SnbtOutput) -> Result<String> {
        Err(Box::new(FeatureNotSupported("SNBT serialisation")))
    }
}
