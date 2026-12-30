use std::{error::Error, str::Utf8Error};

use derive_more::{Display, Error, From};

#[derive(Debug, From, Display, Error)]
pub enum ParseError {
    #[display("Test result is malformed")]
    Malformed,
    #[from]
    #[display("Strum parser failure: {_0}")]
    StrumParseFail(strum::ParseError),
    #[from]
    #[display("UTF-8 error: {_0}")]
    Utf8Error(Utf8Error),
    // this is kinda a stupid way to fix this, but I really don't care
    #[display("Invalid segment header: {:?}", _0)]
    InvalidSegmentHeader(Box<dyn Error + Send + Sync>),
}
impl ParseError {}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::FromRepr)]
enum SegmentType {
    RawNbt = 0x01,
    Snbt = 0x02,
    NbtSnbtEquivalence = 0x03,
    LibraryErrors = 0x04,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::FromRepr)]
enum SegmentStatus {
    Ok = 0x00,
    NotSupported = 0x01,
    Error = 0x80,
}

struct HeaderOutput {
    data_type: SegmentType,
    status: SegmentStatus,
    length: usize,
}
impl HeaderOutput {
    pub fn from_slice(data: &mut &[u8]) -> Result<Self, ParseError> {
        macro_rules! invalid_segment_header {
            ($expr:expr) => {
                || ParseError::InvalidSegmentHeader(crate::utils::SimpleError($expr).into())
            };
        }

        let segment_type = data
            .first()
            .ok_or_else(invalid_segment_header!(
                "Expected segment type, found EOF".to_string()
            ))
            .and_then(|x| {
                SegmentType::from_repr(*x).ok_or_else(invalid_segment_header!(format!(
                    "Invalid segment type id {x}"
                )))
            })?;
        *data = &data[1..];
        let segment_status = data
            .first()
            .ok_or_else(invalid_segment_header!(
                "Expected segment status, found EOF".to_string()
            ))
            .and_then(|x| {
                SegmentStatus::from_repr(*x).ok_or_else(invalid_segment_header!(format!(
                    "Invalid segment type id {x}"
                )))
            })?;
        *data = &data[1..];
        let length = data
            .get(0..size_of::<i64>())
            .ok_or_else(invalid_segment_header!(
                "Expected 8 byte long segment length, found EOF".to_string()
            ))
            .map(|x| {
                i64::from_le_bytes(x.try_into().expect(
                    "0..size_of::<i64>() must have a length compatible with i64::from_le_bytes",
                ))
            })
            .map_err(|e| ParseError::InvalidSegmentHeader(e.into()))?;
        *data = &data[size_of::<i64>()..];
        Ok(Self {
            data_type: segment_type,
            status: segment_status,
            length: length.try_into().map_err(|e: std::num::TryFromIntError| {
                ParseError::InvalidSegmentHeader(e.into())
            })?,
        })
    }
}

pub enum Segment<T> {
    Ok(T),
    NotSupported,
    // Error segments may hold data,
    // but we don't actually care about any data they may hold
    Error,
}
impl<T> Segment<T> {}
impl<'a> Segment<&'a [u8]> {
    fn read_and_advance(
        data: &mut &'a [u8],
        expected_type: SegmentType,
    ) -> Result<Self, ParseError> {
        let header = HeaderOutput::from_slice(data)?;
        if header.data_type != expected_type {
            return Err(ParseError::Malformed);
        }
        let content = data.get(..header.length).ok_or(ParseError::Malformed)?;
        *data = &data[header.length..];
        Ok(match header.status {
            SegmentStatus::Ok => Self::Ok(content),
            SegmentStatus::NotSupported => Self::NotSupported,
            SegmentStatus::Error => Self::Error,
        })
    }

    fn map<T, F, E>(self, mapper: F) -> Result<Segment<T>, E>
    where
        F: FnOnce(&'a [u8]) -> Result<T, E>,
    {
        match self {
            Self::Error => Ok(Segment::Error),
            Self::NotSupported => Ok(Segment::NotSupported),
            Self::Ok(data) => mapper(data).map(|x| Segment::Ok(x)),
        }
    }
}
pub struct RuntimeOutput<'a> {
    pub nbt_data: Segment<&'a [u8]>,
    pub snbt_data: Segment<&'a str>,
    pub structurally_equivalent: Segment<bool>,
    pub errors: Segment<&'a str>,
}
impl<'a> RuntimeOutput<'a> {
    pub fn parse_test_result_output(mut data: &[u8]) -> Result<RuntimeOutput<'_>, ParseError> {
        let nbt_data = Segment::read_and_advance(&mut data, SegmentType::RawNbt)?;
        let snbt_data =
            Segment::read_and_advance(&mut data, SegmentType::Snbt)?.map(str::from_utf8)?;
        let structurally_equivalent =
            Segment::read_and_advance(&mut data, SegmentType::NbtSnbtEquivalence)?.map(|data| {
                const EQUIVALENT_TRUE: u8 = 0xff;
                const EQUIVALENT_FALSE: u8 = 0x00;

                if data.len() > 1 {
                    return Err(ParseError::Malformed);
                }
                Ok(match *data.first().ok_or(ParseError::Malformed)? {
                    EQUIVALENT_TRUE => true,
                    EQUIVALENT_FALSE => false,
                    _ => return Err(ParseError::Malformed),
                })
            })?;
        let errors = Segment::read_and_advance(&mut data, SegmentType::LibraryErrors)?
            .map(str::from_utf8)?;

        Ok(RuntimeOutput {
            nbt_data,
            snbt_data,
            structurally_equivalent,
            errors,
        })
    }
}
