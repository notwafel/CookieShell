//! One HTTP client per timeout, shared by every network service.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// User agent sent by every request.
pub const USER_AGENT: &str = concat!("cookieshell/", env!("CARGO_PKG_VERSION"));

/// A process-wide client for `timeout`; `None` when it cannot be built.
///
/// Built once per distinct timeout and kept for the life of the process, so a
/// reconnect never pays for a new TLS stack.
pub fn client(timeout: Duration) -> Option<&'static reqwest::Client> {
    static CLIENTS: OnceLock<Mutex<HashMap<Duration, &'static reqwest::Client>>> = OnceLock::new();
    let clients = CLIENTS.get_or_init(|| Mutex::new(HashMap::new()));
    // A poisoned lock must not disable HTTP for the rest of the process; the
    // map itself is still consistent, only a builder panicked while holding it.
    let mut clients = clients
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(&client) = clients.get(&timeout) {
        return Some(client);
    }
    let client = match reqwest::Client::builder()
        .timeout(timeout)
        .user_agent(USER_AGENT)
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            tracing::warn!(%error, "cannot build the HTTP client");
            return None;
        }
    };
    let client: &'static reqwest::Client = Box::leak(Box::new(client));
    clients.insert(timeout, client);
    Some(client)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_client_per_timeout() {
        let first = client(Duration::from_secs(10)).expect("client");
        let second = client(Duration::from_secs(10)).expect("client");
        assert!(std::ptr::eq(first, second));
        let other = client(Duration::from_secs(2)).expect("client");
        assert!(!std::ptr::eq(first, other));
    }
}
