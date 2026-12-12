//! driftwm IPC: JSON-lines protocol over the compositor's Unix socket.

pub mod client;
pub mod proto;
pub mod server;
pub mod subscribe;

pub use client::{DriftwmClient, IpcError, socket_path, socket_path_from};
pub use proto::{OutputInfo, ScreenWindow, StateSnapshot, WindowInfo};
pub use subscribe::parse_event;
