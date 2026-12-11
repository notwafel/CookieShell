//! Desktop click handling; camera switching lands in Task 7.

use iced::Task;

use crate::app::{App, Message};

pub fn pressed(_app: &mut App, _index: usize) -> Task<Message> {
    Task::none()
}
