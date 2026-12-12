//! Profile modal: avatar, `$USER`, `~/.face` and picture selection.

use std::path::{Path, PathBuf};

use iced::widget::{button, column, container, image, mouse_area, space, stack, text, text_input};
use iced::{Alignment, ContentFit, Element, Length, Task};

use cookieshell::theme::Theme;

use crate::design;
use crate::message::Message;

/// Avatar file in the home directory.
pub const FACE: &str = ".face";
/// Largest avatar accepted, so a huge file cannot stall the UI.
pub const MAX_FACE_BYTES: u64 = 8 * 1024 * 1024;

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

/// Expand a leading `~/` against `home`; every other path is kept as typed.
pub fn expand_tilde(path: &str, home: &Path) -> PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None => PathBuf::from(path),
    }
}

/// The avatar image, read into memory so a replaced file shows up at once.
///
/// A missing, oversized or undecodable file yields `None`, so the caller falls
/// back to initials instead of rendering a blank square.
pub fn read_face(home: &Path) -> Option<iced::widget::image::Handle> {
    let path = face_path(home);
    let size = std::fs::metadata(&path).ok()?.len();
    if size == 0 || size > MAX_FACE_BYTES {
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    ::image::load_from_memory(&bytes).ok()?;
    Some(iced::widget::image::Handle::from_bytes(bytes))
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
                "--file-filter=Images | *.png *.jpg *.jpeg",
            ],
        ),
        (
            "kdialog",
            &["--getopenfilename", ".", "Images (*.png *.jpg *.jpeg)"],
        ),
    ];
    for (program, args) in dialogs {
        let output = match tokio::process::Command::new(program)
            .args(args)
            .output()
            .await
        {
            Ok(output) => output,
            // Only a missing binary falls through to the next picker.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("Nie można uruchomić {program}: {error}")),
        };
        return selection(output.status.success(), &output.stdout);
    }
    Err("Nie znaleziono zenity ani kdialog — wpisz ścieżkę ręcznie.".to_owned())
}

/// Interpret one picker run: a path, or a cancellation.
fn selection(success: bool, stdout: &[u8]) -> Result<String, String> {
    if !success {
        return Err("Anulowano wybór zdjęcia.".to_owned());
    }
    let path = String::from_utf8_lossy(stdout).trim().to_owned();
    if path.is_empty() {
        Err("Anulowano wybór zdjęcia.".to_owned())
    } else {
        Ok(path)
    }
}

/// Copy `source` to `~/.face` and `~/.face.icon`, readable by every process.
///
/// A target that is already the source is skipped, so picking `~/.face` itself
/// does not truncate the avatar. Each write goes through a temp sibling, so a
/// failure never leaves a half-written file.
pub fn apply_picture(source: &Path, home: &Path) -> Result<(), String> {
    if !source.is_file() {
        return Err(format!("Nie ma pliku {}", source.display()));
    }
    let source = source
        .canonicalize()
        .map_err(|error| format!("Nie można odczytać {}: {error}", source.display()))?;
    for target in [face_path(home), home.join(".face.icon")] {
        if same_file(&source, &target) {
            continue;
        }
        copy_atomic(&source, &target)?;
    }
    Ok(())
}

fn same_file(source: &Path, target: &Path) -> bool {
    target.canonicalize().is_ok_and(|target| target == source)
}

fn copy_atomic(source: &Path, target: &Path) -> Result<(), String> {
    let temporary = crate::save::sibling(target, ".tmp");
    let result = (|| {
        std::fs::copy(source, &temporary)
            .map_err(|error| format!("Nie można zapisać {}: {error}", target.display()))?;
        set_readable(&temporary)?;
        std::fs::rename(&temporary, target)
            .map_err(|error| format!("Nie można zapisać {}: {error}", target.display()))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result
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
    handle: Option<&'a iced::widget::image::Handle>,
    theme: &'a Theme,
) -> Element<'a, Message> {
    let face = format!("~/{FACE}");
    let mut card = column![
        avatar(handle, user, 96.0, theme),
        text(user).size(22.0).color(theme.palette.fg),
        text(face).size(12.0).color(theme.palette.muted),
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

    // The card swallows its own clicks, so only the backdrop closes the modal.
    let card = mouse_area(card).on_press(Message::Noop);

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
#[path = "profile/tests.rs"]
mod tests;
