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
    pub used_gib: f64,
    pub total_gib: f64,
}

pub struct DiskCapacity {
    pub mount: PathBuf,
    pub used_gib: f64,
    pub total_gib: f64,
}

pub struct GpuMetrics {
    pub model: Option<String>,
    pub engine_sum_percent: Option<f32>,
    pub monitor_local_gib: Option<f64>,
    pub dedicated_gib: Option<f64>,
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
    pub temperatures_c: Arc<Vec<(String, f32)>>,
    pub top_ram: Arc<Vec<ProcessMetrics>>,
    pub top_cpu: Arc<Vec<ProcessMetrics>>,
}
