//! Accelerated: shared game rules, spatial queries and authoritative session code.
pub mod arena;
pub mod circuit;
pub mod convoy;
pub mod equipment;
pub mod format;
pub mod network;
pub mod sim;

// `cargo rustc --lib --features handheld --crate-type ...` links the same game
// as a NativeActivity. iOS uses the standalone binary; headless builds stay independent.
#[cfg(feature = "handheld")]
extern crate self as accelerated;
#[cfg(feature = "handheld")]
mod client;
#[cfg(feature = "handheld")]
pub(crate) use client::*;
#[cfg(feature = "handheld")]
mod options;
#[cfg(feature = "handheld")]
use options::Options;

/// Start the activity after Bevy receives the platform handle.
#[cfg(feature = "handheld")]
pub fn accelerated_start() {
    if let Err(error) = game::run(Options::default()) {
        bevy::log::error!("Could not start the mobile client: {error}");
    }
}

#[cfg(all(feature = "handheld", target_os = "android"))]
#[bevy::prelude::bevy_main]
pub fn main() {
    accelerated_start();
}
