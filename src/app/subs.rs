//! Subscriptions: driftwm feed, our own IPC socket, clock tick and events.

use std::time::Duration;

use iced::Subscription;

use crate::ipc;

use super::{App, Message};

impl App {
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            ipc::subscribe::subscription(),
            ipc::server::subscription(),
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick),
            iced::event::listen_with(keyboard_event),
            iced::window::close_events().map(Message::ShellClosed),
        ])
    }
}

fn keyboard_event(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    if matches!(&event, iced::Event::Keyboard(_)) {
        Some(Message::Event(event))
    } else {
        None
    }
}
