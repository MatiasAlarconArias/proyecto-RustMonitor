use std::path::PathBuf;
use std::sync::Arc;

pub struct CpuInfo {
    pub brand: Option<String>,
    pub vendor: Option<String>,
    pub architecture: String,
    pub physical_cores: Option<usize>,
    pub logical_cores: usize,
}

#[derive(Default)]
pub struct CpuMetrics {
    pub usage_percent: f32,
    pub logical_percent: Vec<f32>,
    pub frequencies_mhz: Vec<u64>,
}

#[derive(Default)]
pub struct MemoryMetrics {
    pub available_gib: Option<f64>,
    pub used_gib: f64,
    pub total_gib: f64,
}

pub struct DiskCapacity {
    pub mount: PathBuf,
    pub used_gib: f64,
    pub total_gib: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuReadings {
    pub usage_percent: Option<u32>,
    pub memory_gib: Option<(f64, f64)>,
    pub temperature_c: Option<u32>,
    pub clock_mhz: Option<u32>,
    pub memory_clock_mhz: Option<u32>,
    pub power_w: Option<f64>,
    pub fan_rpm: Option<u32>,
}

pub struct GpuMetrics {
    pub pci: sysinfo::PCI,
    pub readings: GpuReadings,
    pub model: Option<String>,
    pub engine_sum_percent: Option<f32>,
    pub monitor_local_gib: Option<f64>,
    pub dedicated_gib: Option<f64>,
}

pub struct ApplicationMemory {
    pub name: String,
    pub processes: usize,
    pub memory_gib: f64,
}

pub struct ProcessMetrics {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_gib: f64,
}

#[derive(Clone)]
pub struct NetworkMetrics {
    pub interface: String,
    pub received_bytes_per_sec: f64,
    pub transmitted_bytes_per_sec: f64,
}

#[derive(Default)]
pub struct SystemMetrics {
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub disks: Arc<Vec<DiskCapacity>>,
    pub gpus: Vec<GpuMetrics>,
    pub networks: Vec<NetworkMetrics>,
    pub sensor_time: Option<std::time::Instant>,
    pub temperatures_c: Arc<Vec<(String, f32)>>,
    pub top_ram: Arc<Vec<ApplicationMemory>>,
    pub top_cpu: Arc<Vec<ProcessMetrics>>,
}
