use crate::Result;
use crate::harness::Harness;

use java_string::JavaString;
use valence_nbt::Compound;
use version_compare::Version;

#[derive(Clone, Copy)]
pub struct ValenceNbtHarness;

impl Harness for ValenceNbtHarness {
    type NbtOutput = Compound<JavaString>;
    type SnbtOutput = Compound<JavaString>;

    const NAME: &str = "valence_nbt";

    fn new(_version: Version) -> Self
    where
        Self: Sized,
    {
        Self
    }

    fn parse_nbt(&mut self, mut input: &[u8]) -> Result<Self::NbtOutput> {
        Ok(valence_nbt::from_binary(&mut input)?.0)
    }

    fn serialise_nbt(
        &mut self,
        target: &mut impl std::io::Write,
        input: &Self::NbtOutput,
    ) -> Result<()> {
        Ok(valence_nbt::to_binary(input, target, "")?)
    }

    // fn parse_snbt(&mut self, input: &str) -> Result<Self::SnbtOutput> {
    //     match valence_nbt::snbt::from_snbt_str(input)? {
    //         Value::Compound(compound) => {
    //             // stupid workaround to get it to Compound<JavaString> since Compound<JavaString>
    //             // doesn't impl PartialEq<Compound<String>>
    //             let mut buf = Vec::new();
    //             valence_nbt::to_binary(&compound, &mut buf, "")?;
    //             Ok(self.parse_nbt(&buf)?)
    //         }
    //         _ => bail!("expected a compound"),
    //     }
    // }
}
