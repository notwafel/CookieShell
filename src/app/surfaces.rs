//! Which window id belongs to which surface role.

use std::collections::HashMap;

use iced::window::Id;

/// The four layer surfaces the shell owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Bar,
    Panel,
    Scrim,
    Menu,
}

/// Window ids by role; a role is absent while its surface is closed.
#[derive(Debug, Default)]
pub struct Registry {
    ids: HashMap<Role, Id>,
}

impl Registry {
    pub fn role(&self, id: Id) -> Option<Role> {
        self.ids
            .iter()
            .find_map(|(role, window)| (*window == id).then_some(*role))
    }

    pub fn get(&self, role: Role) -> Option<Id> {
        self.ids.get(&role).copied()
    }

    pub fn set(&mut self, role: Role, id: Option<Id>) {
        match id {
            Some(id) => {
                self.ids.insert(role, id);
            }
            None => {
                self.ids.remove(&role);
            }
        }
    }
}
