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
    reserved: HashMap<Id, Role>,
}

impl Registry {
    /// Allocate an id for a surface that has not appeared yet.
    pub fn reserve(&mut self, role: Role) -> Id {
        let id = Id::unique();
        self.reserved.insert(id, role);
        id
    }

    pub fn role(&self, id: Id) -> Option<Role> {
        self.ids
            .iter()
            .find_map(|(role, window)| (*window == id).then_some(*role))
            .or_else(|| self.reserved.get(&id).copied())
    }

    pub fn get(&self, role: Role) -> Option<Id> {
        self.ids.get(&role).copied()
    }

    pub fn has_pending(&self, role: Role) -> bool {
        self.reserved.values().any(|pending| *pending == role)
    }

    pub fn set(&mut self, role: Role, id: Option<Id>) {
        match id {
            Some(id) => {
                self.reserved.remove(&id);
                self.ids.insert(role, id);
            }
            None => {
                self.ids.remove(&role);
            }
        }
    }
}
