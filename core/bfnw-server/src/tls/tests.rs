use std::fs;

use crate::tls::ensure;

#[test]
fn creates_a_certificate_once_and_keeps_it() {
    let dir = std::env::temp_dir().join(format!("bfnw-tls-{}", std::process::id()));
    let path = dir.to_string_lossy().into_owned();
    let hosts = vec!["localhost".to_owned()];
    let first = ensure(&path, &hosts).unwrap_or_else(|e| unreachable!("{e}"));
    let cert = fs::read(&first.cert).unwrap_or_default();
    let second = ensure(&path, &hosts).unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(fs::read(&second.cert).unwrap_or_default(), cert);
    assert!(String::from_utf8_lossy(&cert).starts_with("-----BEGIN CERTIFICATE-----"));
    fs::remove_dir_all(dir).ok();
}
