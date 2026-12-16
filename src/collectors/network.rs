use std::ffi::OsStr;
use sysinfo::Networks;

pub struct Traffic<'a> {
    pub interface: &'a OsStr,
    pub received: u64,
    pub transmitted: u64,
}

pub fn refresh(networks: &mut Networks) {
    networks.refresh(true);
}

/// Bytes transferidos desde la actualización anterior de cada interfaz.
pub fn get_traffic(networks: &Networks) -> impl Iterator<Item = Traffic<'_>> {
    networks.iter().map(|(name, data)| Traffic {
        interface: name,
        received: data.received(),
        transmitted: data.transmitted(),
    })
}
