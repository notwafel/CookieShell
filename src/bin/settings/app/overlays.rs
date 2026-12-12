//! Modal layers drawn above the window card.

use iced::Element;
use iced::widget::stack;

use super::Settings;
use crate::font_picker;
use crate::message::Message;
use crate::profile;

impl Settings {
    /// The page plus whichever modal is open, font picker first.
    pub(crate) fn overlay<'a>(&'a self, root: Element<'a, Message>) -> Element<'a, Message> {
        let mut layers = stack![root];
        if let Some(picker) = &self.font_picker {
            layers = layers.push(font_picker::modal(
                picker,
                &self.fonts.families,
                picker.kind.family(&self.theme.fonts),
                &self.theme,
            ));
        }
        if let Some(state) = &self.profile {
            layers = layers.push(profile::modal(
                state,
                &self.user,
                self.avatar.as_ref(),
                &self.theme,
            ));
        }
        layers.into()
    }
}
