use accelerated::{
    format::Teams,
    network::{Invite, PORT},
    sim::Mode,
};
use std::net::SocketAddr;

// Shared launch settings. Command-line parsing belongs to the native executable.
#[derive(Default)]
#[cfg_attr(feature = "handheld", allow(dead_code))]
pub(crate) struct Options {
    pub(crate) teams: Teams,
    pub(crate) mode: Mode,
    pub(crate) bind: Option<SocketAddr>,
    pub(crate) headless: bool,
    pub(crate) host: bool,
    pub(crate) join: Option<Invite>,
    pub(crate) bot: bool,
    pub(crate) sim: bool,
    pub(crate) demo: bool,
    pub(crate) touch: bool,
    pub(crate) stadium: bool,
    pub(crate) capture: Option<String>,
    pub(crate) seconds: Option<u32>,
    pub(crate) view: String,
    pub(crate) tick: Option<u32>,
    pub(crate) frame: Option<u8>,
}
impl Options {
    pub(crate) fn address(&self) -> SocketAddr {
        self.bind
            .unwrap_or_else(|| SocketAddr::from(([0, 0, 0, 0], PORT)))
    }
}
