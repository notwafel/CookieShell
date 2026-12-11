//! Subscriptions: driftwm feed, one-second clock tick and surface events.

use std::time::Duration;

use iced::Subscription;

use crate::ipc;

use super::{App, Message};

impl App {
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            ipc::subscribe::subscription(),
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick),
            iced::event::listen().map(Message::Event),
            iced::window::close_events().map(Message::ShellClosed),
        ])
    }
}
