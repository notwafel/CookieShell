//! Terminal page edits: Fastfetch writes, shell init and resets.

use cookieshell::config::{Shell, Terminal};
use cookieshell::util::rc_block;

use super::Settings;
use crate::fastfetch;
use crate::pages::desktop::DesktopTab;

impl Settings {
    pub(crate) fn select_desktop_tab(&mut self, tab: DesktopTab) {
        self.desktop_tab = tab;
    }

    pub(crate) fn set_terminal_fastfetch(&mut self, value: bool) {
        self.edit_terminal(|terminal| terminal.fastfetch.enabled = value);
    }

    pub(crate) fn select_fastfetch_logo(&mut self, name: String) {
        let name = fastfetch::normalize_logo(&name).to_owned();
        self.edit_terminal(|terminal| terminal.fastfetch.logo = name);
    }

    pub(crate) fn select_fastfetch_info(&mut self, name: String) {
        let name = fastfetch::normalize_info(&name).to_owned();
        self.edit_terminal(|terminal| terminal.fastfetch.info = name);
    }

    pub(crate) fn select_fastfetch_labels(&mut self, name: String) {
        let name = fastfetch::normalize_labels(&name).to_owned();
        self.edit_terminal(|terminal| terminal.fastfetch.labels = name);
    }

    pub(crate) fn set_fastfetch_colors(&mut self, value: bool) {
        self.edit_terminal(|terminal| terminal.fastfetch.theme_colors = value);
    }

    pub(crate) fn select_shell(&mut self, name: String) {
        let name = Shell::from_name(&name).name().to_owned();
        self.edit_terminal(|terminal| terminal.shell = name);
    }

    pub(crate) fn reset_terminal(&mut self) {
        let defaults = Terminal::default();
        if self.config.terminal == defaults {
            return;
        }
        self.config.terminal = defaults;
        let result = rc_block::remove_all(&self.home).and_then(|()| self.write_terminal());
        self.terminal_error = result
            .err()
            .map(|error| format!("Nie można zapisać konfiguracji terminala: {error}"));
        self.mark_dirty();
    }

    /// Apply `edit`; writes and marks dirty only when a field changed.
    fn edit_terminal(&mut self, edit: impl FnOnce(&mut Terminal)) {
        let mut terminal = self.config.terminal.clone();
        edit(&mut terminal);
        if terminal == self.config.terminal {
            return;
        }
        self.config.terminal = terminal;
        self.apply_terminal();
        self.mark_dirty();
    }

    /// Regenerate the Fastfetch files and the shell init.
    fn apply_terminal(&mut self) {
        let result = self.write_terminal();
        self.terminal_error = result
            .err()
            .map(|error| format!("Nie można zapisać konfiguracji terminala: {error}"));
    }

    /// Disabling removes every shell's init; enabling only writes the selected
    /// shell, so another shell's rc is never edited by a switch.
    fn write_terminal(&self) -> std::io::Result<()> {
        let terminal = &self.config.terminal;
        fastfetch::write(&self.home, &terminal.fastfetch, &self.theme)?;
        if terminal.fastfetch.enabled {
            rc_block::apply(terminal.shell(), true, &self.home)
        } else {
            rc_block::remove_all(&self.home)
        }
    }
}

#[cfg(test)]
#[path = "terminal/tests.rs"]
mod tests;
