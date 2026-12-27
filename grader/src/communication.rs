use std::{error::Error, str::Utf8Error};

use derive_more::{Display, Error, From};

#[derive(Debug, From, Display, Error)]
pub enum ParseError {
    #[display("Test result is malformed")]
    Malformed,
    #[from]
    StrumParseFail(strum::ParseError),
    #[from]
    Utf8Error(Utf8Error),
    // this is kinda a stupid way to fix this, but I really don't care
    #[display("{:?}", _0)]
    InvalidSegmentHeader(Option<Box<dyn Error + Send + Sync>>),
}
impl ParseError {
    const INVALID_SEGMENT_HEADER: ParseError = Self::InvalidSegmentHeader(None);
}

pub struct RuntimeOutput<'a> {
    /// May be an empty slice if nbt serialisation is unsupported
    pub nbt_data: &'a [u8],
    /// May be an empty slice if snbt serialisation is unsupported
    pub snbt_data: &'a str,
    /// [`None`] if NBT or SNBT deserialisation is unsupported
    pub structurally_equivalent: Option<bool>,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::FromRepr)]
enum SegmentType {
    RawNbt = 0x01,
    Snbt = 0x02,
    NbtSnbtEquivalence = 0x03,
}
struct HeaderOutput {
    data_type: SegmentType,
    length: usize,
}
impl HeaderOutput {
    pub fn from_slice(data: &mut &[u8]) -> Result<Self, ParseError> {
        let segment_type = data
            .get(0)
            .ok_or(ParseError::INVALID_SEGMENT_HEADER)
            .and_then(|x| SegmentType::from_repr(*x).ok_or(ParseError::INVALID_SEGMENT_HEADER))?;
        *data = &data[1..];
        let length = data
            .get(0..size_of::<i64>())
            .ok_or(ParseError::INVALID_SEGMENT_HEADER)
            .map(|x| {
                i64::from_le_bytes(x.try_into().expect(
                    "0..size_of::<i64>() must have a length compatible with i64::from_le_bytes",
                ))
            })
            .map_err(|e| ParseError::InvalidSegmentHeader(Some(e.into())))?;
        *data = &data[size_of::<i64>()..];
        Ok(Self {
            data_type: segment_type,
            length: length.try_into().map_err(|e: std::num::TryFromIntError| {
                ParseError::InvalidSegmentHeader(Some(e.into()))
            })?,
        })
    }
}

fn read_segment_and_advance<'a>(
    data: &mut &'a [u8],
    expected_type: SegmentType,
) -> Result<(HeaderOutput, &'a [u8]), ParseError> {
    let header = HeaderOutput::from_slice(data)?;
    if header.data_type != expected_type {
        return Err(ParseError::Malformed);
    }
    let content = data.get(..header.length).ok_or(ParseError::Malformed)?;
    *data = &data[..header.length];
    Ok((header, content))
}

pub fn parse_test_result_output(mut data: &[u8]) -> Result<RuntimeOutput<'_>, ParseError> {
    let (_, nbt_data) = read_segment_and_advance(&mut data, SegmentType::RawNbt)?;
    let snbt_data = str::from_utf8(read_segment_and_advance(&mut data, SegmentType::Snbt)?.1)?;
    let structurally_equivalent = {
        const EQUIVALENT_TRUE: u8 = 0xff;
        const EQUIVALENT_FALSE: u8 = 0x00;

        let (_, segment_data) =
            read_segment_and_advance(&mut data, SegmentType::NbtSnbtEquivalence)?;
        if segment_data.len() > 1 {
            return Err(ParseError::Malformed);
        }
        match segment_data.get(0).copied() {
            None => None,
            Some(EQUIVALENT_TRUE) => Some(true),
            Some(EQUIVALENT_FALSE) => Some(false),
            _ => return Err(ParseError::Malformed),
        }
    };

    Ok(RuntimeOutput {
        nbt_data,
        snbt_data,
        structurally_equivalent,
    })
}
