use sysinfo::Gpus;

pub struct GpuUsage<'a> {
    pub model: Option<&'a str>,
    pub usage: Option<f32>,
    pub used_gib: Option<f64>,
    pub total_gib: Option<f64>,
}

pub fn refresh(gpus: &mut Gpus) {
    gpus.refresh(true);
}

/// En Windows el uso requiere dos muestras del mismo adaptador.
pub fn get_usage(gpus: &Gpus) -> impl Iterator<Item = GpuUsage<'_>> {
    gpus.iter().map(|gpu| GpuUsage {
        model: gpu.model(),
        usage: gpu.usage(),
        used_gib: gpu.used_memory().map(super::to_gib),
        total_gib: gpu.total_memory().map(super::to_gib),
    })
}
