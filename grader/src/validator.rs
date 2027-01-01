use std::array;
use std::env::{self, VarError};
use std::error::Error;
use std::io::{Error as IoError, ErrorKind as IoErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpStream};
use std::time::Duration;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, strum::EnumDiscriminants)]
pub enum ValidatorFormat<'a> {
    Nbt(&'a [u8]) = 0,
    Snbt(&'a str) = 1,
}
impl<'a> ValidatorFormat<'a> {
    #[inline(always)]
    const fn id(&self) -> u8 {
        match self {
            Self::Nbt(_) => 0,
            Self::Snbt(_) => 1,
        }
    }

    const fn to_byte(left: Self, right: Self) -> u8 {
        (left.id()) << 4 | (right.id()) & 15
    }

    const fn as_bytes(self) -> &'a [u8] {
        match self {
            Self::Nbt(x) => x,
            Self::Snbt(x) => x.as_bytes(),
        }
    }
}
impl From<ValidatorFormatDiscriminants> for ValidatorFormat<'static> {
    fn from(value: ValidatorFormatDiscriminants) -> Self {
        use ValidatorFormatDiscriminants::*;
        match value {
            Nbt => Self::Nbt(Default::default()),
            Snbt => Self::Snbt(Default::default()),
        }
    }
}

pub trait Validator {
    type Error;

    fn nbt_to_snbt(&self, nbt: &[u8]) -> Result<String, Self::Error>;

    fn snbt_to_nbt(&self, snbt: &str) -> Result<Vec<u8>, Self::Error>;

    fn is_equal(&self, left: ValidatorFormat, right: ValidatorFormat) -> Result<bool, Self::Error>;
}

pub struct Nbtcp {
    port: u16,
}
impl Nbtcp {
    const DEFAULT_PORT: u16 = 8000;

    pub fn create_new() -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            port: {
                match env::var("ROSETTA_VALIDATOR_PORT") {
                    Ok(s) => s.parse()?,
                    Err(VarError::NotPresent) => Self::DEFAULT_PORT,
                    Err(e) => Err(e)?,
                }
            },
        })
    }

    pub fn open_socket(&self) -> Result<TcpStream, IoError> {
        // Localhost connections should be fast
        const SOCKET_CONN_TIMEOUT: Duration = Duration::from_secs(10);
        TcpStream::connect_timeout(
            &SocketAddrV4::new(Ipv4Addr::LOCALHOST, self.port).into(),
            SOCKET_CONN_TIMEOUT,
        )
    }

    const ACTION_CONVERT: u8 = 0x00;
    const ACTION_COMPARE: u8 = 0x01;

    fn send_conversion_request(
        &self,
        source: ValidatorFormat,
        target: ValidatorFormatDiscriminants,
    ) -> Result<impl Read, IoError> {
        let mut sock = self.open_socket()?;
        sock.write_all(&[
            Self::ACTION_CONVERT,
            ValidatorFormat::to_byte(source, target.into()),
        ])?;
        let data = source.as_bytes();
        sock.write_all(
            &Self::try_len(data)?
        )?;
        sock.write_all(source.as_bytes())?;
        Ok(sock)
    }

    fn try_len(buf: &[u8]) -> Result<[u8; size_of::<u32>()], IoError> {
        u32::try_from(buf.len())
            .map(u32::to_be_bytes)
            .map_err(|e| IoError::new(IoErrorKind::FileTooLarge, e))
    }
}
impl Validator for Nbtcp {
    type Error = IoError;

    fn nbt_to_snbt(&self, nbt: &[u8]) -> Result<String, Self::Error> {
        self.send_conversion_request(
            ValidatorFormat::Nbt(nbt),
            ValidatorFormatDiscriminants::Snbt,
        )
        .and_then(|mut recv| {
            let mut s = String::new();
            recv.read_to_string(&mut s).map(|_| s)
        })
    }

    fn snbt_to_nbt(&self, snbt: &str) -> Result<Vec<u8>, Self::Error> {
        self.send_conversion_request(
            ValidatorFormat::Snbt(snbt),
            ValidatorFormatDiscriminants::Nbt,
        )
        .and_then(|mut recv| {
            let mut b = Vec::new();
            recv.read_to_end(&mut b).map(|_| b)
        })
    }

    fn is_equal(&self, left: ValidatorFormat, right: ValidatorFormat) -> Result<bool, Self::Error> {
        let mut sock = self.open_socket()?;
        sock.write_all(&[Self::ACTION_COMPARE, ValidatorFormat::to_byte(left, right)])?;
        let left_bytes = left.as_bytes();
        let right_bytes = right.as_bytes();
        sock.write_all(&Self::try_len(left_bytes)?)?;
        sock.write_all(&Self::try_len(right_bytes)?)?;
        sock.write_all(left_bytes)?;
        sock.write_all(right_bytes)?;

        let mut response: u8 = 0xff;
        sock.read_exact(array::from_mut(&mut response))?;
        Ok(response != 0)
    }
}
