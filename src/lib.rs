#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod cli;
pub mod config;
pub mod ipc;
pub mod model;
pub mod theme;
pub mod util;
pub mod widgets;
