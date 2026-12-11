//! Open-Meteo current weather: parse, label and a 15 min refresh stream.

use std::sync::OnceLock;
use std::time::Duration;

use futures::stream::{self, Stream};
use iced::Subscription;
use serde_json::Value;

use crate::app::Message;

/// Time between two successful or failed fetches.
const REFRESH: Duration = Duration::from_secs(15 * 60);
/// A fetch slower than this is treated as a failure.
const TIMEOUT: Duration = Duration::from_secs(10);

/// Current conditions for the island label.
#[derive(Debug, Clone, PartialEq)]
pub struct Weather {
    /// Temperature in the configured unit.
    pub temp_c: f32,
    /// WMO weather code from Open-Meteo.
    pub code: u8,
    /// Short label derived from `code`.
    pub label: String,
}

/// Short label for a WMO weather code.
pub fn label(code: u8) -> &'static str {
    match code {
        0 => "Clear",
        1..=2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51..=67 | 80..=82 => "Rain",
        71..=77 | 85..=86 => "Snow",
        95..=99 => "Storm",
        _ => "Unknown",
    }
}

/// Parse an Open-Meteo `current` reply; missing or mistyped fields yield `None`.
pub fn parse_open_meteo(json: &str) -> Option<Weather> {
    let value: Value = serde_json::from_str(json).ok()?;
    let current = value.get("current")?;
    let temp = current.get("temperature_2m")?.as_f64()?;
    let code = u8::try_from(current.get("weather_code")?.as_u64()?).ok()?;
    Some(Weather {
        temp_c: temp as f32,
        code,
        label: label(code).to_owned(),
    })
}

/// Fetch immediately, then every [`REFRESH`]; failures emit `Weather(None)`.
pub fn subscription(latitude: f64, longitude: f64, units: &str) -> Subscription<Message> {
    // Build the shared client up front; `run_with` only accepts a `fn`
    // pointer, so the stream reuses this one through `client()`.
    let _ = client();
    let request = Request {
        latitude: format!("{latitude}"),
        longitude: format!("{longitude}"),
        units: units.to_owned(),
    };
    Subscription::run_with(request, stream)
}

/// One HTTP client for the process, reused by every fetch.
///
/// A client that cannot be built yields `None`; the stream then emits
/// `Weather(None)` on its normal cadence instead of panicking.
fn client() -> Option<&'static reqwest::Client> {
    static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    CLIENT
        .get_or_init(
            || match reqwest::Client::builder().timeout(TIMEOUT).build() {
                Ok(client) => Some(client),
                Err(error) => {
                    tracing::warn!(%error, "cannot build the weather client");
                    None
                }
            },
        )
        .as_ref()
}

/// Fetch parameters; also the subscription identity so config changes refetch.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct Request {
    latitude: String,
    longitude: String,
    units: String,
}

impl Request {
    fn url(&self) -> String {
        let unit = if self.units == "metric" {
            ""
        } else {
            "&temperature_unit=fahrenheit"
        };
        format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code{unit}",
            self.latitude, self.longitude
        )
    }
}

fn stream(request: &Request) -> impl Stream<Item = Message> + use<> {
    let url = request.url();
    stream::unfold((url, true), |(url, first)| async move {
        if !first {
            tokio::time::sleep(REFRESH).await;
        }
        let weather = match client() {
            Some(client) => fetch(client, &url).await,
            None => None,
        };
        Some((Message::Weather(weather), (url, false)))
    })
}

/// One fetch; any error logs and yields `None` so the island hides the label.
async fn fetch(client: &reqwest::Client, url: &str) -> Option<Weather> {
    let response = match client.get(url).send().await {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(%error, "weather fetch failed");
            return None;
        }
    };
    let response = match response.error_for_status() {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(%error, "weather endpoint returned an error");
            return None;
        }
    };
    let body = match response.text().await {
        Ok(body) => body,
        Err(error) => {
            tracing::warn!(%error, "cannot read the weather reply");
            return None;
        }
    };
    match parse_open_meteo(&body) {
        Some(weather) => Some(weather),
        None => {
            tracing::warn!("unexpected weather reply");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_open_meteo_current() {
        let json = r#"{"current":{"temperature_2m":0.4,"weather_code":3}}"#;
        let w = parse_open_meteo(json).unwrap();
        assert_eq!(w.temp_c.round() as i32, 0);
        assert_eq!(w.code, 3);
        assert_eq!(w.label, "Overcast");
    }

    #[test]
    fn maps_wmo_codes_to_labels() {
        let cases = [
            (0, "Clear"),
            (1, "Partly cloudy"),
            (2, "Partly cloudy"),
            (3, "Overcast"),
            (45, "Fog"),
            (48, "Fog"),
            (51, "Rain"),
            (67, "Rain"),
            (80, "Rain"),
            (82, "Rain"),
            (71, "Snow"),
            (77, "Snow"),
            (85, "Snow"),
            (86, "Snow"),
            (95, "Storm"),
            (99, "Storm"),
            (42, "Unknown"),
        ];
        for (code, expected) in cases {
            let json = format!(r#"{{"current":{{"temperature_2m":1.0,"weather_code":{code}}}}}"#);
            assert_eq!(
                parse_open_meteo(&json).unwrap().label,
                expected,
                "code {code}"
            );
        }
    }

    #[test]
    fn rejects_missing_or_mistyped_fields() {
        assert!(parse_open_meteo("not json").is_none());
        assert!(parse_open_meteo("{}").is_none());
        assert!(parse_open_meteo(r#"{"current":{}}"#).is_none());
        assert!(parse_open_meteo(r#"{"current":{"temperature_2m":1.0}}"#).is_none());
        assert!(parse_open_meteo(r#"{"current":{"weather_code":3}}"#).is_none());
        assert!(
            parse_open_meteo(r#"{"current":{"temperature_2m":"1.0","weather_code":3}}"#).is_none()
        );
        assert!(
            parse_open_meteo(r#"{"current":{"temperature_2m":1.0,"weather_code":"3"}}"#).is_none()
        );
        assert!(
            parse_open_meteo(r#"{"current":{"temperature_2m":1.0,"weather_code":-1}}"#).is_none()
        );
    }

    #[test]
    fn builds_open_meteo_url_per_unit() {
        let metric = Request {
            latitude: "51.2465".to_owned(),
            longitude: "22.5684".to_owned(),
            units: "metric".to_owned(),
        };
        let url = metric.url();
        assert!(url.starts_with("https://api.open-meteo.com/v1/forecast?latitude=51.2465"));
        assert!(url.contains("current=temperature_2m,weather_code"));
        assert!(!url.contains("fahrenheit"));

        let imperial = Request {
            units: "imperial".to_owned(),
            ..metric
        };
        assert!(imperial.url().contains("&temperature_unit=fahrenheit"));
    }
}
