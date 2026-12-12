//! External services: their state, or why they are unavailable.

pub mod audio;
pub mod battery;
pub mod bluetooth;
pub mod hostinfo;
pub mod lyrics;
pub mod mpris;
pub mod network;
pub mod power;
pub mod sysinfo;
pub mod tray;
pub mod weather;

/// Every service task stores one of these instead of panicking on failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState<T> {
    Ready(T),
    Unavailable(&'static str),
}
