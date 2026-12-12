//! rc block insert/remove, init paths and drop-in writes.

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
fn remove_strips_every_duplicate_block() {
    let twice = format!("{}{}", insert(RC), block());
    assert_eq!(twice.matches(START).count(), 2);
    assert_eq!(remove(&twice), RC);
    let repaired = insert(&twice);
    assert_eq!(repaired.matches(START).count(), 1);
    assert!(repaired.starts_with(RC));
}

#[test]
fn insert_repairs_a_marker_without_an_end() {
    let partial = format!("{RC}{START}\n{BODY}\n");
    let repaired = insert(&partial);
    assert_eq!(repaired.matches(START).count(), 1);
    assert!(repaired.contains(END));
    assert!(repaired.starts_with(RC));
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
fn crlf_files_round_trip() {
    let crlf = "# my zshrc\r\nexport EDITOR=vim\r\n";
    let once = insert(crlf);
    assert!(once.contains(START));
    assert_eq!(insert(&once), once);
    assert_eq!(remove(&once), crlf);
}

#[test]
fn init_paths_follow_the_shell() {
    let home = Path::new("/home/u");
    assert_eq!(
        init_path_from(None, Shell::Fish, home),
        home.join(".config/fish/conf.d/cookieshell.fish")
    );
    assert_eq!(init_path_from(None, Shell::Zsh, home), home.join(".zshrc"));
    assert_eq!(
        init_path_from(None, Shell::Bash, home),
        home.join(".bashrc")
    );
    assert_eq!(
        init_path_from(Some("/xdg"), Shell::Fish, home),
        Path::new("/xdg/fish/conf.d/cookieshell.fish")
    );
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
fn fish_backs_up_an_existing_drop_in() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let path = init_path(Shell::Fish, home);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "# hand written\n").unwrap();

    apply(Shell::Fish, true, home).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains(START));
    let backup = PathBuf::from(format!("{}.cookieshell.bak", path.display()));
    assert_eq!(std::fs::read_to_string(backup).unwrap(), "# hand written\n");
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
fn remove_all_clears_every_shell() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    for shell in SHELLS {
        apply(*shell, true, home).unwrap();
    }
    remove_all(home).unwrap();
    for shell in SHELLS {
        let path = init_path(*shell, home);
        if path.exists() {
            assert!(!std::fs::read_to_string(&path).unwrap().contains(START));
        }
    }
    assert!(!init_path(Shell::Fish, home).exists());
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

#[cfg(unix)]
#[test]
fn a_symlinked_rc_keeps_the_link_and_its_mode() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let real = home.join("dotfiles/zshrc");
    std::fs::create_dir_all(real.parent().unwrap()).unwrap();
    std::fs::write(&real, RC).unwrap();
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
    let link = home.join(".zshrc");
    std::os::unix::fs::symlink(&real, &link).unwrap();

    apply(Shell::Zsh, true, home).unwrap();
    assert!(
        std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    let text = std::fs::read_to_string(&real).unwrap();
    assert!(text.contains(START));
    let mode = std::fs::metadata(&real).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}
