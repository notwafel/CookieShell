//! Translucent rounded container used inside the panel.

use iced::widget::container;
use iced::{Element, Length};

use crate::theme::Theme;

/// A translucent card with the theme's panel radius and background.
pub fn card<'a, M: 'a>(content: impl Into<Element<'a, M>>, theme: &Theme) -> Element<'a, M> {
    card_width(content, Length::Shrink, theme)
}

/// A card with an explicit width, e.g. `Length::Fill` inside a row.
pub fn card_width<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    width: Length,
    theme: &Theme,
) -> Element<'a, M> {
    let padding = theme.metrics.bar_padding;
    // The card is a shell surface; keep the shared surface styling in one place.
    let style = crate::surfaces::surface_style(theme, theme.window_style.shell_widgets, padding);

    container(content)
        .padding(padding)
        .width(width)
        .style(move |_| style)
        .into()
}
