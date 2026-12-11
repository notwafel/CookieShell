//! Panel visibility and selected tab.

use crate::tabs::{Tab, lyrics_height};

/// Expanded panel state; heights and surface plumbing land in Task 10.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PanelState {
    pub open: bool,
    pub tab: Tab,
    pub lyrics: bool,
}

impl PanelState {
    /// Toggle the panel; returns the new open state.
    pub fn toggle(&mut self) -> bool {
        self.open = !self.open;
        self.open
    }

    /// Open the panel on `tab`; returns the new open state.
    pub fn open_tab(&mut self, tab: Tab) -> bool {
        self.open = true;
        self.tab = tab;
        self.open
    }

    /// Close the panel; returns the new open state.
    pub fn close(&mut self) -> bool {
        self.open = false;
        self.open
    }

    /// Surface height for the selected tab and lyrics mode.
    pub fn height(&self) -> u16 {
        if self.tab == Tab::Music && self.lyrics {
            lyrics_height()
        } else {
            self.tab.height()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabs::lyrics_height;

    #[test]
    fn toggle_opens_once_and_closes() {
        let mut p = PanelState::default();
        assert!(p.toggle());
        assert!(p.open);
        assert!(!p.toggle());
        assert!(!p.open);
    }

    #[test]
    fn height_tracks_the_selected_tab() {
        let mut p = PanelState::default();
        assert_eq!(p.height(), Tab::Today.height());
        p.open_tab(Tab::System);
        assert_eq!(p.height(), Tab::System.height());
        p.open_tab(Tab::Music);
        assert_eq!(p.height(), Tab::Music.height());
    }

    #[test]
    fn lyrics_mode_changes_height() {
        let mut p = PanelState::default();
        p.open_tab(Tab::Music);
        let h = p.height();
        p.lyrics = true;
        assert_eq!(p.height(), lyrics_height());
        assert_ne!(p.height(), h);
    }

    #[test]
    fn lyrics_does_not_change_other_tabs() {
        let mut p = PanelState::default();
        p.open_tab(Tab::Today);
        p.lyrics = true;
        assert_eq!(p.height(), Tab::Today.height());
    }
}
