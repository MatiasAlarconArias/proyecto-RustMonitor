use crate::models::metrics::{GpuMetrics, GpuReadings};
use nvml_wrapper::{
    Nvml,
    enum_wrappers::device::{Clock, TemperatureSensor},
};

use sysinfo::Gpus;

pub fn init_nvml() -> Option<Nvml> {
    let path = std::path::PathBuf::from(std::env::var_os("SystemRoot")?)
        .join("System32")
        .join("nvml.dll");
    Nvml::builder().lib_path(path.as_os_str()).init().ok()
}

fn memory(used: u64, total: u64) -> Option<(f64, f64)> {
    (total > 0 && used <= total).then(|| (super::to_gib(used), super::to_gib(total)))
}

fn read(nvml: &Nvml, pci: &sysinfo::PCI) -> Option<GpuReadings> {
    let device = nvml.device_by_pci_bus_id(pci.to_string()).ok()?;
    Some(GpuReadings {
        usage_percent: device
            .utilization_rates()
            .ok()
            .map(|r| r.gpu)
            .filter(|v| *v <= 100),
        memory_gib: device
            .memory_info()
            .ok()
            .and_then(|m| memory(m.used, m.total)),
        temperature_c: device.temperature(TemperatureSensor::Gpu).ok(),
        clock_mhz: device.clock_info(Clock::Graphics).ok(),
        memory_clock_mhz: device.clock_info(Clock::Memory).ok(),
        power_w: device.power_usage().ok().map(|mw| f64::from(mw) / 1000.0),
        fan_rpm: device.fan_speed_rpm(0).ok(),
    })
}

#[test]
fn validates_global_memory() {
    assert_eq!(memory(0, 8 << 30), Some((0.0, 8.0)));
    assert_eq!(memory(3 << 30, 8 << 30), Some((3.0, 8.0)));
    assert_eq!(memory(1, 0), None);
    assert_eq!(memory(9, 8), None);
}

pub fn refresh(gpus: &mut Gpus) {
    gpus.refresh(true);
}

/// En Windows el uso requiere dos muestras del mismo adaptador.
pub fn get_usage(gpus: &Gpus, nvml: Option<&Nvml>) -> impl Iterator<Item = GpuMetrics> {
    gpus.iter().map(move |gpu| GpuMetrics {
        pci: gpu.pci().clone(),
        readings: nvml.and_then(|n| read(n, gpu.pci())).unwrap_or_default(),
        model: gpu.model().map(str::to_owned),
        engine_sum_percent: gpu.usage(),
        monitor_local_gib: gpu.used_memory().map(super::to_gib),
        dedicated_gib: gpu.total_memory().map(super::to_gib),
    })
}
