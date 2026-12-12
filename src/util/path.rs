//! Path helpers shared by the shell and the settings app.

use std::path::{Path, PathBuf};

/// `$HOME`, or `.` when it is unset.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Expand a leading `~/` against `home`; every other path is kept as typed.
pub fn expand_tilde(path: &str, home: &Path) -> PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None => PathBuf::from(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tilde_expands_only_at_the_start() {
        let home = Path::new("/home/u");
        assert_eq!(expand_tilde("~/pics/a.png", home), home.join("pics/a.png"));
        assert_eq!(expand_tilde("/abs/a.png", home), Path::new("/abs/a.png"));
        assert_eq!(
            expand_tilde("~other/a.png", home),
            Path::new("~other/a.png")
        );
        assert_eq!(expand_tilde("", home), Path::new(""));
    }
}
