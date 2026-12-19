use crate::models::metrics::NetworkMetrics;
use std::time::Duration;
use sysinfo::Networks;

pub fn refresh(networks: &mut Networks) {
    networks.refresh(true);
}

pub fn get_traffic(networks: &Networks, elapsed: Duration) -> impl Iterator<Item = NetworkMetrics> {
    networks.iter().map(move |(name, data)| NetworkMetrics {
        interface: name.to_string_lossy().into_owned(),
        received_bytes_per_sec: rate(data.received(), elapsed),
        transmitted_bytes_per_sec: rate(data.transmitted(), elapsed),
    })
}

// Solo se llama después de dos lecturas separadas por el intervalo de red.
fn rate(bytes: u64, elapsed: Duration) -> f64 {
    bytes as f64 / elapsed.as_secs_f64()
}

#[test]
fn uses_actual_sample_duration() {
    assert_eq!(rate(1500, Duration::from_millis(1250)), 1200.0);
}
