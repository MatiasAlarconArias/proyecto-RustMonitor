use crate::models::metrics::GpuMetrics;
use sysinfo::Gpus;

pub fn refresh(gpus: &mut Gpus) {
    gpus.refresh(true);
}

/// En Windows el uso requiere dos muestras del mismo adaptador.
pub fn get_usage(gpus: &Gpus) -> impl Iterator<Item = GpuMetrics> {
    gpus.iter().map(|gpu| GpuMetrics {
        model: gpu.model().map(str::to_owned),
        engine_sum_percent: gpu.usage(),
        monitor_local_gib: gpu.used_memory().map(super::to_gib),
        dedicated_gib: gpu.total_memory().map(super::to_gib),
    })
}
