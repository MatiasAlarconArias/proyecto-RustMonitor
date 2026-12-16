pub mod cpu;
pub mod disk;
pub mod gpu;
pub mod memory;
pub mod network;
pub mod process;
pub mod temperature;

fn to_gib(bytes: u64) -> f64 {
    bytes as f64 / 1_073_741_824.0
}

#[test]
fn converts_fractional_gib() {
    assert_eq!(to_gib(3 * (1 << 29)), 1.5);
}
