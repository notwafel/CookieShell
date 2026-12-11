//! Collapsed island placeholder; Task 9 adds weather and volume.

use iced::Element;

use crate::app::{App, Message};

pub fn collapsed(app: &App) -> Element<'_, Message> {
    iced::widget::text(format!("{}   {}", app.clock_date, app.clock_time))
        .size(app.theme.text.size)
        .color(app.theme.palette.fg)
        .into()
}
