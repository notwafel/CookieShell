//! Subscriptions: driftwm feed, our own IPC socket, clock tick, weather,
//! island animation frames and events.

use std::time::Duration;

use iced::Subscription;

use crate::ipc;
use crate::services::weather;

use super::{App, Message};

impl App {
    pub fn subscription(&self) -> Subscription<Message> {
        let weather = if self.cfg.island.show_weather {
            weather::subscription(
                self.cfg.modules.weather.latitude,
                self.cfg.modules.weather.longitude,
                &self.cfg.modules.weather.units,
            )
        } else {
            Subscription::none()
        };
        Subscription::batch([
            ipc::subscribe::subscription(),
            ipc::server::subscription(),
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick),
            animation(self.island.settled()),
            weather,
            iced::event::listen_with(keyboard_event),
            iced::window::close_events().map(Message::ShellClosed),
        ])
    }
}

/// 16 ms frames only while the island width is moving.
fn animation(settled: bool) -> Subscription<Message> {
    if settled {
        Subscription::none()
    } else {
        iced::time::every(Duration::from_millis(16)).map(|_| Message::AnimationTick)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_subscribes_only_while_moving() {
        assert_eq!(animation(true).units(), 0);
        assert_eq!(animation(false).units(), 1);
    }
}
