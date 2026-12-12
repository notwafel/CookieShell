//! Profile modal: avatar, `$USER`, `~/.face` and picture selection.

use std::path::{Path, PathBuf};

use iced::widget::{button, column, container, image, mouse_area, space, stack, text, text_input};
use iced::{Alignment, ContentFit, Element, Length, Task};

use cookieshell::theme::Theme;

use crate::design;
use crate::message::Message;

/// Avatar file in the home directory.
pub const FACE: &str = ".face";

/// State of the open modal.
#[derive(Debug, Clone, Default)]
pub struct ProfileState {
    /// Manually typed picture path, shown after both dialogs fail.
    pub path_input: String,
    /// Reveal the text field.
    pub manual: bool,
    pub error: Option<String>,
}

/// `$HOME/.face`.
pub fn face_path(home: &Path) -> PathBuf {
    home.join(FACE)
}

/// `$HOME`, or `.` when it is unset.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// The avatar image, read into memory so a replaced file shows up at once.
pub fn read_face(home: &Path) -> Option<iced::widget::image::Handle> {
    std::fs::read(face_path(home))
        .ok()
        .map(iced::widget::image::Handle::from_bytes)
}

/// Up to two uppercase initials; `?` when the name has no letters.
pub fn initials(user: &str) -> String {
    let letters: String = user
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    if letters.is_empty() {
        "?".to_owned()
    } else {
        letters
    }
}

/// Circular avatar: the picture when present, initials otherwise.
pub fn avatar<'a>(
    handle: Option<&'a iced::widget::image::Handle>,
    user: &str,
    size: f32,
    theme: &Theme,
) -> Element<'a, Message> {
    if let Some(handle) = handle {
        return image(handle.clone())
            .width(size)
            .height(size)
            .border_radius(size / 2.0)
            .content_fit(ContentFit::Cover)
            .into();
    }
    let accent = theme.palette.accent;
    container(text(initials(user)).size(size * 0.34).color(accent))
        .center_x(size)
        .center_y(size)
        .style(move |_theme| container::Style {
            background: Some(iced::Background::Color(design::alpha(accent, 0.18))),
            border: iced::Border {
                radius: (size / 2.0).into(),
                ..iced::Border::default()
            },
            text_color: Some(accent),
            ..container::Style::default()
        })
        .into()
}

/// Ask `zenity`, then `kdialog`, for an image path.
pub fn pick() -> Task<Message> {
    Task::perform(pick_path(), Message::PicturePicked)
}

async fn pick_path() -> Result<String, String> {
    let dialogs: [(&str, &[&str]); 2] = [
        (
            "zenity",
            &[
                "--file-selection",
                "--file-filter=Images | *.png *.jpg *.jpeg *.webp",
            ],
        ),
        (
            "kdialog",
            &[
                "--getopenfilename",
                ".",
                "Images (*.png *.jpg *.jpeg *.webp)",
            ],
        ),
    ];
    for (program, args) in dialogs {
        let Ok(output) = tokio::process::Command::new(program)
            .args(args)
            .output()
            .await
        else {
            continue;
        };
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if !path.is_empty() {
                return Ok(path);
            }
        }
    }
    Err("Nie znaleziono zenity ani kdialog — wpisz ścieżkę ręcznie.".to_owned())
}

/// Copy `source` to `~/.face` and `~/.face.icon`, readable by every process.
pub fn apply_picture(source: &str, home: &Path) -> Result<(), String> {
    let source = Path::new(source);
    if !source.is_file() {
        return Err(format!("Nie ma pliku {}", source.display()));
    }
    for target in [face_path(home), home.join(".face.icon")] {
        std::fs::copy(source, &target)
            .map_err(|error| format!("Nie można zapisać {}: {error}", target.display()))?;
        set_readable(&target)?;
    }
    Ok(())
}

#[cfg(unix)]
fn set_readable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644))
        .map_err(|error| format!("Nie można ustawić uprawnień {}: {error}", path.display()))
}

#[cfg(not(unix))]
fn set_readable(_path: &Path) -> Result<(), String> {
    Ok(())
}

/// Modal body: dimmed backdrop plus the profile card.
pub fn modal<'a>(
    state: &'a ProfileState,
    user: &'a str,
    home: &'a Path,
    handle: Option<&'a iced::widget::image::Handle>,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let face = face_path(home);
    let mut card = column![
        avatar(handle, user, 96.0, theme),
        text(user).size(22.0).color(theme.palette.fg),
        text(face.display().to_string())
            .size(12.0)
            .color(theme.palette.muted),
        button(text("Zmień zdjęcie").size(14.0))
            .padding([8, 16])
            .style(design::primary_button(theme))
            .on_press(Message::ChangePicture),
    ]
    .spacing(14)
    .align_x(Alignment::Center);

    if state.manual {
        card = card.push(
            text_input("Ścieżka do zdjęcia", &state.path_input)
                .on_input(Message::PictureInputChanged)
                .style(design::input(theme))
                .padding(10),
        );
        card = card.push(
            button(text("Zastosuj").size(14.0))
                .padding([6, 14])
                .style(design::primary_button(theme))
                .on_press(Message::ApplyPictureInput),
        );
    }
    if let Some(error) = &state.error {
        card = card.push(text(error).size(12.0).color(theme.palette.danger));
    }

    let fill = theme.palette.fg;
    let border = theme.palette.border;
    let card = container(card)
        .padding(24)
        .width(360)
        .style(move |_theme| container::Style {
            background: Some(iced::Background::Color(design::alpha(fill, 0.04))),
            border: iced::Border {
                color: border,
                width: 1.0,
                radius: 22.0.into(),
            },
            ..container::Style::default()
        });
    let backdrop = mouse_area(
        container(space())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(design::scrim()),
    )
    .on_press(Message::CloseProfile);

    stack![
        backdrop,
        container(card)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .width(Length::Fill)
            .height(Length::Fill)
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_missing_face_has_no_avatar() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read_face(dir.path()).is_none());
    }

    #[test]
    fn an_existing_face_is_read() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(face_path(dir.path()), b"png").unwrap();
        assert!(read_face(dir.path()).is_some());
    }

    #[test]
    fn applying_a_picture_copies_both_face_files() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.png");
        std::fs::write(&source, b"image").unwrap();
        apply_picture(source.to_str().unwrap(), dir.path()).unwrap();
        assert_eq!(
            std::fs::read(face_path(dir.path())).unwrap(),
            b"image".to_vec()
        );
        assert_eq!(
            std::fs::read(dir.path().join(".face.icon")).unwrap(),
            b"image".to_vec()
        );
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
    fn a_missing_picture_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(apply_picture("/nonexistent/picture.png", dir.path()).is_err());
    }
}
