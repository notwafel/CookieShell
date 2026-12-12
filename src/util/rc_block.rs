//! Idempotent `# >>> cookieshell >>>` block for shell rc files.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::Shell;
use crate::util::env_file;

/// First line of the generated block.
pub const START: &str = "# >>> cookieshell >>>";
/// Last line of the generated block.
pub const END: &str = "# <<< cookieshell <<<";
/// The line the block wraps.
pub const BODY: &str = "command -v fastfetch >/dev/null && fastfetch";

/// The marked block, newline-terminated.
pub fn block() -> String {
    format!("{START}\n{BODY}\n{END}\n")
}

/// Append the block unless it is already present.
pub fn insert(text: &str) -> String {
    if has_block(text) {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len() + block().len() + 1);
    out.push_str(text);
    if !text.is_empty() && !text.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&block());
    out
}

/// Remove the block, leaving every other line as it was.
pub fn remove(text: &str) -> String {
    let Some(start) = text.find(START) else {
        return text.to_owned();
    };
    let rest = &text[start..];
    let end = match rest.find(END) {
        Some(end) => start + end + END.len(),
        None => text.len(),
    };
    let end = match text[end..].strip_prefix('\n') {
        Some(_) => end + 1,
        None => end,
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
    match shell {
        Shell::Fish => home.join(".config/fish/conf.d/cookieshell.fish"),
        Shell::Zsh => home.join(".zshrc"),
        Shell::Bash => home.join(".bashrc"),
    }
}

/// Fish uses a drop-in instead of editing its rc.
pub fn is_drop_in(shell: Shell) -> bool {
    matches!(shell, Shell::Fish)
}

/// Write or remove the shell init; other shells' files are never touched.
pub fn apply(shell: Shell, enabled: bool, home: &Path) -> io::Result<()> {
    let path = init_path(shell, home);
    if is_drop_in(shell) {
        return if enabled {
            env_file::write(&path, &block())
        } else {
            remove_if_exists(&path)
        };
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

/// Remove `path` when it exists; a missing file is success.
fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Keep one copy of the user's rc before the first edit.
fn backup(path: &Path) -> io::Result<()> {
    let backup = PathBuf::from(format!("{}.cookieshell.bak", path.display()));
    if !backup.exists() {
        fs::copy(path, &backup)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RC: &str = "# my zshrc\nexport EDITOR=vim\nalias ll='ls -l'\n";

    #[test]
    fn insert_appends_the_block_once() {
        let once = insert(RC);
        assert!(once.starts_with(RC));
        assert!(once.contains(START));
        assert!(once.contains(BODY));
        assert!(once.contains(END));
        assert_eq!(insert(&once), once, "second insert is a no-op");
        assert_eq!(once.matches(START).count(), 1);
    }

    #[test]
    fn remove_restores_the_surrounding_text() {
        assert_eq!(remove(&insert(RC)), RC);
        assert_eq!(remove(RC), RC, "nothing to remove");
        assert_eq!(remove(&insert(&insert(RC))), RC);
    }

    #[test]
    fn insert_after_remove_is_stable() {
        let once = insert(RC);
        let twice = insert(&remove(&once));
        assert_eq!(twice, once);
    }

    #[test]
    fn insert_handles_text_without_a_trailing_newline() {
        let text = "export EDITOR=vim";
        let inserted = insert(text);
        assert!(inserted.starts_with(text));
        assert!(inserted.contains(START));
        assert!(!remove(&inserted).contains(START));
    }

    #[test]
    fn init_paths_follow_the_shell() {
        let home = Path::new("/home/u");
        assert_eq!(
            init_path(Shell::Fish, home),
            home.join(".config/fish/conf.d/cookieshell.fish")
        );
        assert_eq!(init_path(Shell::Zsh, home), home.join(".zshrc"));
        assert_eq!(init_path(Shell::Bash, home), home.join(".bashrc"));
        assert!(is_drop_in(Shell::Fish));
        assert!(!is_drop_in(Shell::Zsh));
        assert!(!is_drop_in(Shell::Bash));
    }

    #[test]
    fn fish_writes_and_removes_a_drop_in() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        apply(Shell::Fish, true, home).unwrap();
        let path = init_path(Shell::Fish, home);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(BODY));
        assert!(text.contains(START));
        assert!(!home.join(".zshrc").exists());

        apply(Shell::Fish, false, home).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn zsh_edits_only_the_zshrc() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let zshrc = home.join(".zshrc");
        let bashrc = home.join(".bashrc");
        std::fs::write(&zshrc, RC).unwrap();
        std::fs::write(&bashrc, RC).unwrap();

        apply(Shell::Zsh, true, home).unwrap();
        let edited = std::fs::read_to_string(&zshrc).unwrap();
        assert!(edited.contains(START));
        assert_eq!(std::fs::read_to_string(&bashrc).unwrap(), RC);

        apply(Shell::Zsh, false, home).unwrap();
        assert_eq!(std::fs::read_to_string(&zshrc).unwrap(), RC);
        assert_eq!(std::fs::read_to_string(&bashrc).unwrap(), RC);
    }

    #[test]
    fn applying_twice_keeps_one_block_and_no_temporary() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let bashrc = home.join(".bashrc");
        std::fs::write(&bashrc, RC).unwrap();
        apply(Shell::Bash, true, home).unwrap();
        apply(Shell::Bash, true, home).unwrap();
        let text = std::fs::read_to_string(&bashrc).unwrap();
        assert_eq!(text.matches(START).count(), 1);
        assert!(!home.join(".bashrc.tmp").exists());
    }
}
