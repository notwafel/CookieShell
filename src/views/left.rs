//! Left zone placeholder; Task 7 adds logo, desktops and title.

use iced::Element;

use crate::app::{App, Message};

pub fn view(_app: &App) -> Element<'_, Message> {
    iced::widget::text("").into()
}
