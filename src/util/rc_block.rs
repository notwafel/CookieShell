//! Idempotent `# >>> cookieshell >>>` block for shell rc files.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::Shell;
use crate::util::env_file;
use crate::util::path::config_base;

/// First line of the generated block.
pub const START: &str = "# >>> cookieshell >>>";
/// Last line of the generated block.
pub const END: &str = "# <<< cookieshell <<<";
/// The line the block wraps.
pub const BODY: &str = "command -v fastfetch >/dev/null && fastfetch";

/// Every shell whose init we may write.
pub const SHELLS: &[Shell] = &[Shell::Fish, Shell::Zsh, Shell::Bash];

/// The marked block, newline-terminated.
pub fn block() -> String {
    format!("{START}\n{BODY}\n{END}\n")
}

/// Append the block; repair a partial marker and collapse duplicates.
pub fn insert(text: &str) -> String {
    if has_block(text) {
        let start = text.find(START);
        let end = text.find(END);
        let healthy =
            text.matches(START).count() == 1 && matches!((start, end), (Some(s), Some(e)) if s < e);
        if healthy {
            return text.to_owned();
        }
        return insert(&remove(text));
    }
    let mut out = String::with_capacity(text.len() + block().len() + 1);
    out.push_str(text);
    if !text.is_empty() && !text.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&block());
    out
}

/// Remove every marked block, leaving the rest of the text as it was.
pub fn remove(text: &str) -> String {
    let mut out = text.to_owned();
    loop {
        let next = remove_one(&out);
        if next == out {
            return out;
        }
        out = next;
    }
}

/// Remove the first block; a marker without an end marker runs to EOF.
fn remove_one(text: &str) -> String {
    let Some(start) = text.find(START) else {
        return text.to_owned();
    };
    let rest = &text[start..];
    let end = match rest.find(END) {
        Some(end) => start + end + END.len(),
        None => text.len(),
    };
    let end = if text[end..].starts_with("\r\n") {
        end + 2
    } else if text[end..].starts_with('\n') {
        end + 1
    } else {
        end
    };
    let mut out = String::with_capacity(text.len() - (end - start));
    out.push_str(&text[..start]);
    out.push_str(&text[end..]);
    out
}

/// Whether `text` already carries our block.
pub fn has_block(text: &str) -> bool {
    text.contains(START)
}

/// rc file or drop-in the shell sources at startup.
pub fn init_path(shell: Shell, home: &Path) -> PathBuf {
    let xdg = std::env::var("XDG_CONFIG_HOME").ok();
    init_path_from(xdg.as_deref(), shell, home)
}

/// Same as [`init_path`] with an explicit `$XDG_CONFIG_HOME`.
pub fn init_path_from(xdg: Option<&str>, shell: Shell, home: &Path) -> PathBuf {
    match shell {
        Shell::Fish => config_base(xdg, home).join("fish/conf.d/cookieshell.fish"),
        Shell::Zsh => home.join(".zshrc"),
        Shell::Bash => home.join(".bashrc"),
    }
}

/// Fish uses a drop-in instead of editing its rc.
pub fn is_drop_in(shell: Shell) -> bool {
    matches!(shell, Shell::Fish)
}

/// Write or remove the shell init.
pub fn apply(shell: Shell, enabled: bool, home: &Path) -> io::Result<()> {
    let path = init_path(shell, home);
    if is_drop_in(shell) {
        return apply_drop_in(&path, enabled);
    }
    let existing = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    let next = if enabled {
        insert(&existing)
    } else {
        remove(&existing)
    };
    if next == existing {
        return Ok(());
    }
    if path.exists() {
        backup(&path)?;
    }
    env_file::write(&path, &next)
}

/// Remove our block or drop-in from every shell.
pub fn remove_all(home: &Path) -> io::Result<()> {
    for shell in SHELLS {
        apply(*shell, false, home)?;
    }
    Ok(())
}

/// Fish drop-in: write it when enabled, remove it when disabled.
fn apply_drop_in(path: &Path, enabled: bool) -> io::Result<()> {
    if !enabled {
        return remove_if_exists(path);
    }
    let existing = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    if existing == block() {
        return Ok(());
    }
    if path.exists() {
        backup(path)?;
    }
    env_file::write(path, &block())
}

/// Remove `path` when it exists; a missing file is success.
fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Keep one copy of the user's file before the first edit.
fn backup(path: &Path) -> io::Result<()> {
    let backup = PathBuf::from(format!("{}.cookieshell.bak", path.display()));
    if !backup.exists() {
        fs::copy(path, &backup)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "rc_block/tests.rs"]
mod tests;
