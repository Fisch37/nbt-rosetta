use crate::Result;
use crate::harness::Harness;

use crab_nbt::Nbt;
use version_compare::Version;

#[derive(Clone, Copy)]
pub struct CrabNbtHarness;

impl Harness for CrabNbtHarness {
    type NbtOutput = Nbt;
    type SnbtOutput = Nbt;

    const NAME: &str = "crab_nbt";

    fn new(_version: Version) -> Self
    where
        Self: Sized,
    {
        Self
    }

    fn parse_nbt(&mut self, mut input: &[u8]) -> Result<Self::NbtOutput> {
        Ok(Nbt::read_unnamed(&mut input)?)
    }

    fn serialise_nbt(
        &mut self,
        target: &mut impl std::io::Write,
        input: &Self::NbtOutput,
    ) -> Result<()> {
        Ok(input.write_to_writer(target)?)
    }
}
