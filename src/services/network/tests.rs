//! Network parsing and NetworkManager payload tests.

use super::*;
use zbus::zvariant::{OwnedValue, Value};

#[test]
fn signal_bars_bucket_boundaries() {
    assert_eq!(signal_bars(0), 0);
    assert_eq!(signal_bars(20), 1);
    assert_eq!(signal_bars(50), 2);
    assert_eq!(signal_bars(80), 3);
    assert_eq!(signal_bars(100), 4);
}

#[test]
fn signal_bars_cover_every_bucket_edge() {
    assert_eq!(signal_bars(1), 1);
    assert_eq!(signal_bars(21), 2);
    assert_eq!(signal_bars(51), 3);
    assert_eq!(signal_bars(81), 4);
    assert_eq!(signal_bars(255), 4);
}

#[test]
fn decodes_ssid_bytes_lossily() {
    assert_eq!(decode_ssid(b"home"), "home");
    assert_eq!(decode_ssid(b""), "");
    assert_eq!(decode_ssid(&[0xff, 0xfe]), "\u{fffd}\u{fffd}");
}

#[test]
fn formats_the_first_ipv4_address() {
    assert_eq!(
        ipv4_from_address(&[192, 168, 1, 5, 24]),
        Some("192.168.1.5".to_owned())
    );
    assert_eq!(ipv4_from_address(&[10]), None);
    assert_eq!(ipv4_from_address(&[]), None);
}

#[test]
fn picks_the_active_wifi_device_over_the_primary() {
    // Idle WiFi: no connection to follow.
    assert_eq!(wifi_connection(&[("/dev/wifi", 2, "/")]), None);
    // Active WiFi.
    assert_eq!(
        wifi_connection(&[("/dev/wifi", 2, "/conn/1")]),
        Some("/conn/1")
    );
    // Ethernet primary plus an active WiFi device.
    assert_eq!(
        wifi_connection(&[("/dev/eth", 1, "/conn/0"), ("/dev/wifi", 2, "/conn/1"),]),
        Some("/conn/1")
    );
    // No WiFi device at all.
    assert_eq!(wifi_connection(&[("/dev/eth", 1, "/conn/0")]), None);
    // First active WiFi device wins over an idle one.
    assert_eq!(
        wifi_connection(&[("/dev/wifi0", 2, "/"), ("/dev/wifi1", 2, "/conn/2"),]),
        Some("/conn/2")
    );
}

#[test]
fn decodes_the_ssid_payload_shape() {
    let payload = OwnedValue::try_from(Value::from(b"home".to_vec())).unwrap();
    let bytes = Vec::<u8>::try_from(payload).unwrap();
    assert_eq!(decode_ssid(&bytes), "home");
}

#[test]
fn decodes_the_ip4_addresses_payload_shape() {
    let payload = OwnedValue::try_from(Value::from(vec![vec![192u8, 168, 1, 5, 24]])).unwrap();
    let addresses = Vec::<Vec<u8>>::try_from(payload).unwrap();
    assert_eq!(
        addresses.first().and_then(|entry| ipv4_from_address(entry)),
        Some("192.168.1.5".to_owned())
    );
}
