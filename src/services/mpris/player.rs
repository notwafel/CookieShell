//! Session-bus discovery, player reads and the poll stream.

use std::collections::HashMap;

use futures::stream::{self, Stream};
use iced::Subscription;
use tokio::sync::mpsc;
use zbus::zvariant::OwnedValue;
use zbus::{Connection, Proxy};

use crate::app::Message;
use crate::services::ServiceState;

use super::art::load_art;
use super::{
    CALL_TIMEOUT, Command, Error, POLL, Playback, PlayerState, length_from_pairs, metadata_pairs,
    player_names, preference_order, track_from_pairs,
};

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

/// Send one control to the preferred player.
pub async fn command(command: Command) -> Result<(), Error> {
    let conn = Connection::session().await?;
    let proxy = match tokio::time::timeout(CALL_TIMEOUT, select(&conn)).await {
        Ok(result) => result?.ok_or(Error::NoPlayer)?,
        Err(_) => return Err(Error::Timeout),
    };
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

/// One overall deadline for a whole poll pass, not one per property.
async fn read(conn: &Connection, previous_ms: u64) -> Result<Option<PlayerState>, Error> {
    match tokio::time::timeout(CALL_TIMEOUT, read_inner(conn, previous_ms)).await {
        Ok(result) => result,
        Err(_) => Err(Error::Timeout),
    }
}

async fn read_inner(conn: &Connection, previous_ms: u64) -> Result<Option<PlayerState>, Error> {
    for (proxy, status) in candidates(conn).await? {
        let Ok(metadata) = proxy
            .get_property::<HashMap<String, OwnedValue>>("Metadata")
            .await
        else {
            continue;
        };
        let pairs = metadata_pairs(&metadata);
        let (title, artist, album, art_url) = track_from_pairs(&pairs);
        let position_ms = match proxy.get_property::<i64>("Position").await {
            Ok(micros) => (micros.max(0) as u64) / 1000,
            // A failed read must not restart the bar at zero.
            Err(_) => previous_ms,
        };
        let state = PlayerState {
            status,
            title,
            artist,
            album,
            art_url,
            art: None,
            position_ms,
            length_ms: length_from_pairs(&pairs),
            can_go_next: proxy
                .get_property::<bool>("CanGoNext")
                .await
                .unwrap_or(false),
            can_go_previous: proxy
                .get_property::<bool>("CanGoPrevious")
                .await
                .unwrap_or(false),
        };
        return Ok(Some(state));
    }
    Ok(None)
}

/// Readable players in preference order: playing first, then bus order.
async fn candidates(conn: &Connection) -> Result<Vec<(Proxy<'static>, Playback)>, Error> {
    let mut readable = Vec::new();
    for name in bus_names(conn).await? {
        let Ok(proxy) = Proxy::new_owned(conn.clone(), name, PATH, PLAYER).await else {
            continue;
        };
        let Ok(status) = proxy.get_property::<String>("PlaybackStatus").await else {
            continue;
        };
        readable.push((proxy, Playback::from_status(&status)));
    }

    let statuses: Vec<Playback> = readable.iter().map(|(_, status)| *status).collect();
    let mut slots: Vec<Option<_>> = readable.into_iter().map(Some).collect();
    let mut ordered = Vec::with_capacity(slots.len());
    for index in preference_order(&statuses) {
        if let Some(player) = slots[index].take() {
            ordered.push(player);
        }
    }
    Ok(ordered)
}

async fn bus_names(conn: &Connection) -> Result<Vec<String>, Error> {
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
    let names: Vec<String> = names
        .into_iter()
        .map(|name| name.as_str().to_owned())
        .collect();
    Ok(player_names(&names).into_iter().cloned().collect())
}

async fn select(conn: &Connection) -> Result<Option<Proxy<'static>>, Error> {
    Ok(candidates(conn)
        .await?
        .into_iter()
        .next()
        .map(|(proxy, _)| proxy))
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

struct Poll {
    conn: Option<Connection>,
    first: bool,
    warned: bool,
    art_url: Option<String>,
    position_ms: u64,
    art_tx: mpsc::UnboundedSender<String>,
}

impl Poll {
    fn new(art_tx: mpsc::UnboundedSender<String>) -> Self {
        Self {
            conn: None,
            first: false,
            warned: false,
            art_url: None,
            position_ms: 0,
            art_tx,
        }
    }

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
        match read(&conn, self.position_ms).await {
            Ok(Some(player)) => {
                self.warned = false;
                self.position_ms = player.position_ms;
                // Artwork loads out of band; the player message never waits.
                if player.art_url != self.art_url {
                    self.art_url = player.art_url.clone();
                    if let Some(url) = player.art_url.clone() {
                        let _ = self.art_tx.send(url);
                    }
                }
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
}

fn stream(_key: &(bool, bool)) -> impl Stream<Item = Message> + use<> {
    let (art_tx, art_rx) = mpsc::unbounded_channel();
    let polls = stream::unfold(Poll::new(art_tx), |mut poll| async move {
        let message = poll.next().await;
        Some((message, poll))
    });
    let art = stream::unfold(art_rx, |mut art_rx| async move {
        let url = art_rx.recv().await?;
        let bytes = load_art(&url).await;
        Some((Message::MusicArt { url, bytes }, art_rx))
    });
    stream::select(polls, art)
}

fn unavailable() -> Message {
    Message::Music(ServiceState::Unavailable("no MPRIS player"))
}
