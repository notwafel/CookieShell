//! Session-bus discovery, player reads and the poll stream.

use std::collections::HashMap;
use std::future::Future;

use futures::stream::{self, Stream};
use iced::Subscription;
use zbus::zvariant::OwnedValue;
use zbus::{Connection, Proxy};

use crate::app::Message;
use crate::services::ServiceState;

use super::art::load_art;
use super::{
    CALL_TIMEOUT, Command, Error, POLL, Playback, PlayerState, is_player, length_from_pairs,
    metadata_pairs, track_from_pairs,
};

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

/// Read the preferred player, or `None` when no player answers.
pub async fn get() -> Result<Option<PlayerState>, Error> {
    let conn = Connection::session().await?;
    read(&conn).await
}

/// Send one control to the preferred player.
pub async fn command(command: Command) -> Result<(), Error> {
    let conn = Connection::session().await?;
    let proxy = select(&conn).await?.ok_or(Error::NoPlayer)?;
    match command {
        Command::PlayPause => call(&proxy, "PlayPause", &()).await,
        Command::Next => call(&proxy, "Next", &()).await,
        Command::Previous => call(&proxy, "Previous", &()).await,
        Command::Seek(delta) => call(&proxy, "Seek", &(delta,)).await,
    }
}

/// Poll while the Music tab or the island menu is visible.
pub fn subscription(key: (bool, bool)) -> Subscription<Message> {
    Subscription::run_with(key, stream)
}

async fn read(conn: &Connection) -> Result<Option<PlayerState>, Error> {
    let mut fallback = None;
    for name in player_names(conn).await? {
        let Ok(proxy) = Proxy::new_owned(conn.clone(), name, PATH, PLAYER).await else {
            continue;
        };
        let Some(status) = timed(proxy.get_property::<String>("PlaybackStatus")).await else {
            continue;
        };
        let Some(metadata) =
            timed(proxy.get_property::<HashMap<String, OwnedValue>>("Metadata")).await
        else {
            continue;
        };
        let pairs = metadata_pairs(&metadata);
        let (title, artist, album, art_url) = track_from_pairs(&pairs);
        let status = Playback::from_status(&status);
        let state = PlayerState {
            status,
            title,
            artist,
            album,
            art_url,
            art: None,
            position_ms: timed(proxy.get_property::<i64>("Position"))
                .await
                .map_or(0, |micros| (micros.max(0) as u64) / 1000),
            length_ms: length_from_pairs(&pairs),
            can_go_next: timed(proxy.get_property::<bool>("CanGoNext"))
                .await
                .unwrap_or(false),
            can_go_previous: timed(proxy.get_property::<bool>("CanGoPrevious"))
                .await
                .unwrap_or(false),
        };
        if status.is_playing() {
            return Ok(Some(state));
        }
        if fallback.is_none() {
            fallback = Some(state);
        }
    }
    Ok(fallback)
}

async fn player_names(conn: &Connection) -> Result<Vec<String>, Error> {
    let dbus = match tokio::time::timeout(CALL_TIMEOUT, zbus::fdo::DBusProxy::new(conn)).await {
        Ok(Ok(proxy)) => proxy,
        Ok(Err(error)) => return Err(Error::Bus(error)),
        Err(_) => return Err(Error::Timeout),
    };
    let names = match tokio::time::timeout(CALL_TIMEOUT, dbus.list_names()).await {
        Ok(Ok(names)) => names,
        Ok(Err(error)) => return Err(Error::Bus(error.into())),
        Err(_) => return Err(Error::Timeout),
    };
    Ok(names
        .into_iter()
        .filter(|name| is_player(name.as_str()))
        .map(|name| name.as_str().to_owned())
        .collect())
}

async fn select(conn: &Connection) -> Result<Option<Proxy<'static>>, Error> {
    let mut fallback = None;
    for name in player_names(conn).await? {
        let Ok(proxy) = Proxy::new_owned(conn.clone(), name, PATH, PLAYER).await else {
            continue;
        };
        let Some(status) = timed(proxy.get_property::<String>("PlaybackStatus")).await else {
            continue;
        };
        if Playback::from_status(&status).is_playing() {
            return Ok(Some(proxy));
        }
        if fallback.is_none() {
            fallback = Some(proxy);
        }
    }
    Ok(fallback)
}

async fn call<B>(proxy: &Proxy<'_>, method: &str, body: &B) -> Result<(), Error>
where
    B: serde::Serialize + zbus::zvariant::Type,
{
    match tokio::time::timeout(CALL_TIMEOUT, proxy.call_method(method, body)).await {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(error)) => Err(Error::Bus(error)),
        Err(_) => Err(Error::Timeout),
    }
}

async fn timed<T>(future: impl Future<Output = zbus::Result<T>>) -> Option<T> {
    match tokio::time::timeout(CALL_TIMEOUT, future).await {
        Ok(Ok(value)) => Some(value),
        _ => None,
    }
}

#[derive(Default)]
struct Poll {
    conn: Option<Connection>,
    first: bool,
    warned: bool,
    art_url: Option<String>,
    art: Option<iced::widget::image::Handle>,
}

impl Poll {
    async fn next(&mut self) -> Message {
        if !self.first {
            tokio::time::sleep(POLL).await;
        }
        self.first = false;
        if self.conn.is_none() {
            match Connection::session().await {
                Ok(conn) => self.conn = Some(conn),
                Err(error) => {
                    self.warn(&Error::Bus(error));
                    return unavailable();
                }
            }
        }
        let Some(conn) = self.conn.clone() else {
            return unavailable();
        };
        match read(&conn).await {
            Ok(Some(mut player)) => {
                self.warned = false;
                self.attach_art(&mut player).await;
                Message::Music(ServiceState::Ready(player))
            }
            Ok(None) => unavailable(),
            Err(error) => {
                self.warn(&error);
                self.conn = None;
                unavailable()
            }
        }
    }

    fn warn(&mut self, error: &Error) {
        if !self.warned {
            tracing::warn!(%error, "cannot read the MPRIS player");
            self.warned = true;
        }
    }

    async fn attach_art(&mut self, player: &mut PlayerState) {
        if player.art_url != self.art_url {
            self.art_url = player.art_url.clone();
            self.art = None;
            if let Some(url) = player.art_url.as_deref() {
                self.art = load_art(url).await;
            }
        }
        player.art = self.art.clone();
    }
}

fn stream(_key: &(bool, bool)) -> impl Stream<Item = Message> + use<> {
    stream::unfold(Poll::default(), |mut poll| async move {
        let message = poll.next().await;
        Some((message, poll))
    })
}

fn unavailable() -> Message {
    Message::Music(ServiceState::Unavailable("no MPRIS player"))
}
