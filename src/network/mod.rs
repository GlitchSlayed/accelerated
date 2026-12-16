//! A fixed-tick, server-authoritative room for up to 64 runners per side.
//! Clients send input only. Snapshots are independently decodable and authenticated.
mod client;
mod server;
mod wire;
pub use client::Client;
pub use server::{Server, ServerThread};
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::str::FromStr;

pub const PORT: u16 = 38130;
const MAX_DGRAM: usize = 1200;
const REDUNDANCY: usize = 10;
const ROOM_FORMAT: &[u8; 4] = b"ORB6";
const SNAP_INTERVAL: u64 = 4;
const TIMEOUT: u64 = 5 * 120;
const CODEBOOK: &[u8] = b"23456789abcdefghjkmnpqrstuvwxyz";
pub type RoomKey = [u8; 32];

#[derive(Clone)]
pub struct Invite {
    pub address: SocketAddr,
    pub code: String,
}
impl Invite {
    pub fn generate(address: SocketAddr) -> io::Result<Self> {
        let mut entropy = [0u8; 16];
        getrandom::fill(&mut entropy).map_err(|_| io::Error::other("OS entropy unavailable"))?;
        let code = entropy
            .iter()
            .map(|b| CODEBOOK[*b as usize % CODEBOOK.len()] as char)
            .collect();
        Ok(Self { address, code })
    }
    fn key(&self) -> RoomKey {
        blake3::derive_key(
            "Accelerated Orbitbreak room key protocol v1",
            self.code.as_bytes(),
        )
    }
    pub fn as_text(&self) -> String {
        format!("{}#{}", self.address, self.code)
    }
    pub fn local(&self) -> Self {
        let mut invite = self.clone();
        if invite.address.ip().is_unspecified() {
            invite.address =
                SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, self.address.port()));
        }
        invite
    }
}
impl FromStr for Invite {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let (addr, key) = s
            .trim()
            .split_once('#')
            .or_else(|| s.trim().split_once('/'))
            .ok_or("Expected IP:port#roomcode")?;
        let address = addr
            .parse::<SocketAddr>()
            .or_else(|_| {
                addr.parse::<Ipv4Addr>()
                    .map(|ip| SocketAddr::V4(SocketAddrV4::new(ip, PORT)))
            })
            .map_err(|_| "Expected a numeric IP address, optionally with a port")?;
        let code = key.to_ascii_lowercase();
        if code.len() != 16 || !code.bytes().all(|b| CODEBOOK.contains(&b)) {
            return Err("Check the 16-character room code".into());
        }
        if address.port() == 0 || address.ip().is_unspecified() || address.ip().is_multicast() {
            return Err("Use the host's IP and port".into());
        }
        Ok(Self { address, code })
    }
}
