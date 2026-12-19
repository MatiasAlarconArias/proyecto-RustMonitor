use crate::models::metrics::CpuInfo;
use sysinfo::System;

// ==========================================
// ACTUALIZACIÓN DE MÉTRICAS
// ==========================================

/// Actualiza las métricas del procesador.
pub fn refresh(system: &mut System) {
    system.refresh_cpu_usage();
}

// ==========================================
// INFORMACIÓN ESTÁTICA
// ==========================================

/// Obtiene la marca y modelo del procesador.
pub fn get_brand(system: &System) -> Option<&str> {
    system.cpus().first().map(|cpu| cpu.brand())
}

/// Obtiene el identificador del fabricante.
pub fn get_vendor(system: &System) -> Option<&str> {
    system.cpus().first().map(|cpu| cpu.vendor_id())
}

/// Obtiene la arquitectura del procesador.
pub fn get_architecture() -> String {
    System::cpu_arch()
}

/// Obtiene la cantidad de núcleos físicos.
pub fn get_physical_cores() -> Result<usize, sysinfo::Error> {
    System::physical_core_count()
}

/// Obtiene la cantidad de procesadores lógicos.
pub fn get_logical_cores(system: &System) -> usize {
    system.cpus().len()
}

// ==========================================
// MÉTRICAS DINÁMICAS
// ==========================================

/// Obtiene el porcentaje global de uso de CPU.
pub fn get_usage(system: &System) -> f32 {
    system.global_cpu_usage()
}

/// Obtiene el porcentaje de uso por procesador lógico.
pub fn get_usage_per_core(system: &System) -> impl Iterator<Item = f32> + '_ {
    system.cpus().iter().map(|cpu| cpu.usage())
}

pub fn refresh_frequencies(system: &mut System, frequencies: &mut Vec<u64>) {
    system.refresh_cpu_frequency();
    frequencies.clear();
    frequencies.extend(system.cpus().iter().map(|cpu| cpu.frequency()));
}

pub fn info(system: &System) -> CpuInfo {
    CpuInfo {
        brand: get_brand(system).map(str::to_owned),
        vendor: get_vendor(system).map(str::to_owned),
        architecture: get_architecture(),
        physical_cores: get_physical_cores().ok(),
        logical_cores: get_logical_cores(system),
    }
}
