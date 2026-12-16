use sysinfo::Components;

pub fn refresh(components: &mut Components) {
    components.refresh(true);
}

/// Solo incluye sensores que entregan una lectura en grados Celsius.
pub fn get_temperatures(components: &Components) -> impl Iterator<Item = (&str, f32)> {
    components
        .iter()
        .filter_map(|sensor| sensor.temperature().map(|value| (sensor.label(), value)))
}
