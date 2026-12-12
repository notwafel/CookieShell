//! Today tab: calendar model and month grid.

use chrono::{DateTime, Datelike, Local};
use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length};

use crate::app::{App, Message};
use crate::theme::Theme;

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const CELL_HEIGHT: f32 = 24.0;

/// Calendar facts for one day, independent of iced.
#[derive(Debug, Clone, PartialEq)]
pub struct TodayModel {
    pub weekday: String,
    pub day: u32,
    pub month_name: String,
    pub year: i32,
    /// Monday-first cells; leading blanks, then `1..=days_in_month`.
    pub grid: Vec<Option<u8>>,
}

impl TodayModel {
    pub fn for_date(date: &DateTime<Local>) -> Self {
        Self {
            weekday: date.format("%A").to_string(),
            day: date.day(),
            month_name: date.format("%B").to_string(),
            year: date.year(),
            grid: crate::util::time::month_grid(date.year(), date.month())
                .into_iter()
                .map(|day| day.map(|day| day as u8))
                .collect(),
        }
    }
}

/// Today tab body.
pub fn view(app: &App) -> Element<'_, Message> {
    view_model(&TodayModel::for_date(&Local::now()), &app.theme)
}

fn view_model<'a>(model: &TodayModel, theme: &'a Theme) -> Element<'a, Message> {
    let header = row![
        text(format!("{} {}", model.month_name, model.year))
            .size(theme.text.size + 4.0)
            .color(theme.palette.fg),
        container(text("")).width(Length::Fill),
        text(model.weekday.clone())
            .size(theme.text.size)
            .color(theme.palette.muted),
    ]
    .align_y(Alignment::Center);

    let weekdays = row(WEEKDAYS
        .iter()
        .map(|name| {
            container(
                text(*name)
                    .size(theme.text.size - 1.0)
                    .color(theme.palette.muted),
            )
            .width(Length::Fill)
            .center_x(Length::Fill)
            .into()
        })
        .collect::<Vec<Element<'a, Message>>>())
    .spacing(4);

    let mut grid = column![].spacing(4);
    for week in model.grid.chunks(7) {
        let mut cells = row![].spacing(4);
        for day in week {
            cells = cells.push(day_cell(*day, model.day, theme));
        }
        grid = grid.push(cells);
    }

    container(column![header, weekdays, grid].spacing(10))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn day_cell<'a>(day: Option<u8>, today: u32, theme: &Theme) -> Element<'a, Message> {
    let highlighted = day.is_some_and(|day| u32::from(day) == today);
    let background = highlighted.then(|| {
        let accent = theme.palette.accent;
        Background::Color(iced::Color { a: 0.22, ..accent })
    });
    let foreground = if highlighted {
        theme.palette.accent
    } else {
        theme.palette.fg
    };
    let label = day.map(|day| day.to_string()).unwrap_or_default();

    container(text(label).size(theme.text.size).color(foreground))
        .width(Length::Fill)
        .height(Length::Fixed(CELL_HEIGHT))
        .center_x(Length::Fill)
        .center_y(Length::Fixed(CELL_HEIGHT))
        .style(move |_| container::Style {
            background,
            border: Border {
                radius: 6.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn reference() -> TodayModel {
        TodayModel::for_date(&Local.with_ymd_and_hms(2026, 12, 11, 12, 0, 0).unwrap())
    }

    #[test]
    fn reads_weekday_day_and_month() {
        let model = reference();
        assert_eq!(model.weekday, "Friday");
        assert_eq!(model.day, 11);
        assert_eq!(model.month_name, "December");
        assert_eq!(model.year, 2026);
    }

    #[test]
    fn grid_starts_on_monday_and_marks_the_month() {
        let model = reference();
        assert_eq!(model.grid.first(), Some(&None)); // Mon 30 Nov
        assert_eq!(model.grid.get(1), Some(&Some(1))); // Tue 1 Dec
        assert_eq!(model.grid.iter().filter(|cell| cell.is_some()).count(), 31);
    }

    #[test]
    fn thirty_day_month_has_thirty_cells() {
        let model = TodayModel::for_date(&Local.with_ymd_and_hms(2026, 4, 15, 12, 0, 0).unwrap());
        assert_eq!(model.month_name, "April");
        assert_eq!(model.grid.iter().filter(|cell| cell.is_some()).count(), 30);
        assert!(!model.grid.contains(&Some(31)));
    }
}
