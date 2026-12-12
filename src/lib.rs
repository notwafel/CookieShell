#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod app;
pub mod cli;
pub mod config;
pub mod doctor;
pub mod fonts;
pub mod ipc;
pub mod model;
pub mod services;
pub mod surfaces;
pub mod tabs;
pub mod theme;
pub mod util;
pub mod views;
pub mod widgets;
