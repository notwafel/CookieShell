//! Per-user cache directories under `~/.cache/cookieshell`.

use std::path::PathBuf;

/// `~/.cache/cookieshell/<name>`; `None` without `HOME`.
pub fn dir(name: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".cache/cookieshell").join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_directory_under_the_home_cache() {
        let path = dir("lyrics").expect("HOME is set in tests");
        assert!(path.ends_with(".cache/cookieshell/lyrics"));
        assert!(path.is_absolute());
    }
}
