//! Panel visibility and selected tab.

use crate::tabs::Tab;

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
}
