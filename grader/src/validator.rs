use std::env;
use std::error::Error;
use std::io::{Error as IoError, Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpStream};
use std::time::Duration;

pub trait Validator {
    type Error;

    fn nbt_to_snbt(&self, nbt: &[u8]) -> Result<String, Self::Error>;

    fn snbt_to_nbt(&self, snbt: &str) -> Result<Vec<u8>, Self::Error>;
}

#[repr(u8)]
enum NbtcpFormats {
    Nbt = 0,
    Snbt = 1,
}
impl NbtcpFormats {
    const fn to_byte(from: NbtcpFormats, to: NbtcpFormats) -> u8 {
        (from as u8) << 4 | (to as u8) & 15
    }
}

pub struct Nbtcp {
    port: u16,
}
impl Nbtcp {
    pub fn create_new() -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            port: 8000, /*env::var("ROSETTA_VALIDATOR_PORT")?.parse()?*/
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

    fn send_conversion_request(
        &self,
        data: &[u8],
        source: NbtcpFormats,
        target: NbtcpFormats,
    ) -> Result<impl Read, IoError> {
        let mut sock = self.open_socket()?;
        sock.write_all(&[NbtcpFormats::to_byte(source, target)])?;
        sock.write_all(data)?;
        Ok(sock)
    }
}
impl Validator for Nbtcp {
    type Error = IoError;

    fn nbt_to_snbt(&self, nbt: &[u8]) -> Result<String, Self::Error> {
        self.send_conversion_request(nbt, NbtcpFormats::Nbt, NbtcpFormats::Snbt)
            .and_then(|mut recv| {
                let mut s = String::new();
                recv.read_to_string(&mut s).map(|_| s)
            })
    }

    fn snbt_to_nbt(&self, snbt: &str) -> Result<Vec<u8>, Self::Error> {
        self.send_conversion_request(snbt.as_bytes(), NbtcpFormats::Snbt, NbtcpFormats::Nbt)
            .and_then(|mut recv| {
                let mut b = Vec::new();
                recv.read_to_end(&mut b).map(|_| b)
            })
    }
}
