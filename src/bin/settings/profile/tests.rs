//! Profile helpers: avatar reading, picture selection and copying.

use std::path::Path;

use super::*;

/// A 1x1 transparent PNG, the smallest file `image` accepts.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, // signature
    0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, // IHDR
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, // 1x1
    0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, // depth, CRC
    0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, // IDAT
    0x78, 0xda, 0x63, 0x64, 0x60, 0xf8, 0x5f, 0x0f, 0x00, // data
    0x02, 0x87, 0x01, 0x80, 0xeb, 0x47, 0xba, 0x92, // data, CRC
    0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, // IEND
    0xae, 0x42, 0x60, 0x82, // CRC
];

#[test]
fn face_path_is_the_hidden_file_in_home() {
    assert_eq!(face_path(Path::new("/home/u")), Path::new("/home/u/.face"));
}

#[test]
fn initials_use_up_to_two_name_parts() {
    assert_eq!(initials("alice"), "A");
    assert_eq!(initials("alice smith"), "AS");
    assert_eq!(initials("  "), "?");
}

#[test]
fn tilde_expands_against_home() {
    let home = Path::new("/home/u");
    assert_eq!(expand_tilde("~/pics/a.png", home), home.join("pics/a.png"));
    assert_eq!(expand_tilde("/abs/a.png", home), Path::new("/abs/a.png"));
    assert_eq!(
        expand_tilde("~other/a.png", home),
        Path::new("~other/a.png")
    );
}

#[test]
fn a_missing_face_has_no_avatar() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_face(dir.path()).is_none());
}

#[test]
fn a_valid_picture_is_read() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(face_path(dir.path()), PNG).unwrap();
    assert!(read_face(dir.path()).is_some());
}

#[test]
fn a_corrupt_face_has_no_avatar() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(face_path(dir.path()), b"not an image").unwrap();
    assert!(read_face(dir.path()).is_none());
}

#[test]
fn an_oversized_face_has_no_avatar() {
    let dir = tempfile::tempdir().unwrap();
    let bytes = vec![0u8; (MAX_FACE_BYTES + 1) as usize];
    std::fs::write(face_path(dir.path()), bytes).unwrap();
    assert!(read_face(dir.path()).is_none());
}

#[test]
fn applying_a_picture_copies_both_face_files() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.png");
    std::fs::write(&source, PNG).unwrap();
    apply_picture(&source, dir.path()).unwrap();
    assert_eq!(std::fs::read(face_path(dir.path())).unwrap(), PNG);
    assert_eq!(std::fs::read(dir.path().join(".face.icon")).unwrap(), PNG);
    assert!(!crate::save::sibling(&face_path(dir.path()), ".tmp").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(face_path(dir.path()))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o644);
    }
}

#[test]
fn picking_the_face_itself_keeps_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let face = face_path(dir.path());
    std::fs::write(&face, PNG).unwrap();
    apply_picture(&face, dir.path()).unwrap();
    assert_eq!(std::fs::read(&face).unwrap(), PNG);
    assert_eq!(std::fs::read(dir.path().join(".face.icon")).unwrap(), PNG);
}

#[test]
fn an_oversized_picked_picture_is_rejected_before_overwriting() {
    let dir = tempfile::tempdir().unwrap();
    let face = face_path(dir.path());
    std::fs::write(&face, PNG).unwrap();
    let source = dir.path().join("huge.png");
    std::fs::write(&source, vec![0u8; (MAX_FACE_BYTES + 1) as usize]).unwrap();

    assert!(apply_picture(&source, dir.path()).is_err());
    assert_eq!(std::fs::read(&face).unwrap(), PNG, "the old face survives");
}

#[test]
fn a_missing_picture_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(apply_picture(Path::new("/nonexistent/picture.png"), dir.path()).is_err());
}

#[test]
fn a_picked_path_is_returned() {
    assert_eq!(
        selection(true, b"/home/u/a.png\n"),
        Ok("/home/u/a.png".to_owned())
    );
}

#[test]
fn a_cancelled_or_empty_selection_is_an_error() {
    assert!(selection(false, b"/home/u/a.png").is_err());
    assert!(selection(true, b"  \n").is_err());
}
