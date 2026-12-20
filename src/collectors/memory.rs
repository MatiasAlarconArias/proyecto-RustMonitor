use sysinfo::System;

pub fn refresh(system: &mut System) {
    system.refresh_memory_specifics(sysinfo::MemoryRefreshKind::nothing().with_ram());
}

pub fn get_used_gib(system: &System) -> f64 {
    super::to_gib(system.used_memory())
}

pub fn get_total_gib(system: &System) -> f64 {
    super::to_gib(system.total_memory())
}

pub fn get_available_gib(system: &System) -> Option<f64> {
    let available = system.available_memory();
    let total = system.total_memory();
    (total > 0 && available <= total).then(|| super::to_gib(available))
}

#[test]
fn used_does_not_exceed_total() {
    let mut system = System::new().unwrap();
    refresh(&mut system);
    assert!(get_available_gib(&system).unwrap() <= get_total_gib(&system));
    assert!(get_total_gib(&system) > 0.0);
    assert!(get_used_gib(&system) <= get_total_gib(&system));
}
