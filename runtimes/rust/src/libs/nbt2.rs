use std::marker::PhantomData;

use crate::Result;
use crate::harness::Harness;

use anyhow::anyhow;
use nbt2::prelude::*;
use version_compare::Version;

#[derive(Clone, Copy)]
pub struct Nbt2Harness<'a> {
    snbt_encode_options: SnbtEncodeOptions,
    snbt_decode_options: SnbtDecodeOptions,
    nbt_encode_options: NbtEncodeOptions,
    nbt_decode_options: NbtDecodeOptions,
    _phantom: PhantomData<fn(&'a ())>,
}

impl<'a> Harness for Nbt2Harness<'a> {
    type NbtOutput = OwnedTag;
    type SnbtOutput = OwnedTag;

    const NAME: &str = "nbt2";

    fn new(version: Version) -> Self
    where
        Self: Sized,
    {
        if version >= Version::from("1.21.5").unwrap() {
            Self {
                snbt_encode_options: SnbtEncodeOptions::JAVA_1_21_5,
                nbt_encode_options: NbtEncodeOptions::JAVA_1_21_5,
                snbt_decode_options: SnbtDecodeOptions::JAVA_1_21_5,
                nbt_decode_options: NbtDecodeOptions::JAVA_1_21_5,
                _phantom: PhantomData,
            }
        } else if version >= Version::from("1.14.0").unwrap() {
            Self {
                snbt_encode_options: SnbtEncodeOptions::JAVA_1_14_0,
                nbt_encode_options: NbtEncodeOptions::JAVA_1_12_0,
                snbt_decode_options: SnbtDecodeOptions::JAVA_1_14_0,
                nbt_decode_options: NbtDecodeOptions::JAVA_1_12_0,
                _phantom: PhantomData,
            }
        } else if version >= Version::from("1.12.0").unwrap() {
            Self {
                snbt_encode_options: SnbtEncodeOptions::JAVA_1_12_0,
                nbt_encode_options: NbtEncodeOptions::JAVA_1_12_0,
                snbt_decode_options: SnbtDecodeOptions::JAVA_1_12_0,
                nbt_decode_options: NbtDecodeOptions::JAVA_1_12_0,
                _phantom: PhantomData,
            }
        } else if version >= Version::from("1.2.1").unwrap() {
            Self {
                snbt_encode_options: SnbtEncodeOptions::JAVA_1_2_1,
                nbt_encode_options: NbtEncodeOptions::JAVA_1_2_1,
                snbt_decode_options: SnbtDecodeOptions::JAVA_1_2_1,
                nbt_decode_options: NbtDecodeOptions::JAVA_1_2_1,
                _phantom: PhantomData,
            }
        } else {
            Self {
                snbt_encode_options: SnbtEncodeOptions::JAVA_1_0_0,
                nbt_encode_options: NbtEncodeOptions::JAVA_1_0_0,
                snbt_decode_options: SnbtDecodeOptions::JAVA_1_0_0,
                nbt_decode_options: NbtDecodeOptions::JAVA_1_0_0,
                _phantom: PhantomData,
            }
        }
    }

    fn parse_nbt(&self, input: &[u8]) -> Result<Self::NbtOutput> {
        nbt2::winnow::combinator::alt((
            nbt2::nbt::parsers::root_compound_parser(self.nbt_decode_options).map(|(k, v)| {
                OwnedTag::Compound(vec![(
                    k.into(),
                    OwnedTag::Compound(
                        v.into_iter()
                            .map(|(k, v)| (k.into(), v.into_owned()))
                            .collect(),
                    ),
                )])
            }),
            nbt2::nbt::parsers::unnamed_compound_parser(self.nbt_decode_options).map(|v| {
                v.into_iter()
                    .map(|(k, v)| (k.into(), v.into_owned()))
                    .collect()
            }),
        ))
        .parse(input)
        .map_err(|e| anyhow!("failed to parse nbt: {e:?}"))
    }

    fn parse_snbt(&self, input: &str) -> Result<Self::SnbtOutput> {
        snbt_parser(self.snbt_decode_options)
            .parse(input)
            .map_err(|e| anyhow!("failed to parse snbt: {e:?}"))
    }

    fn serialise_nbt(
        &self,
        target: &mut impl std::io::Write,
        input: &Self::NbtOutput,
    ) -> Result<()> {
        if let OwnedTag::Compound(compound) = input
            && compound.len() == 1
            && compound[0].0.is_empty()
        {
            target.write_all(&[compound[0].1.tag() as u8, 0, 0])?;
            compound[0]
                .1
                .write_untagged(target, self.nbt_encode_options)?;
        } else {
            input.write(target, self.nbt_encode_options)?;
        }

        Ok(())
    }

    fn serialise_snbt(&self, input: &Self::SnbtOutput) -> Result<String> {
        Ok(input.display(self.snbt_encode_options).to_string())
    }

    fn serialise_nbt_to_snbt(&self, input: &Self::NbtOutput) -> Result<String> {
        self.serialise_snbt(input)
    }
}
