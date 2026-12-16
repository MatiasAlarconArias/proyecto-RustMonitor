use sysinfo::System;

// ==========================================
// ACTUALIZACIÓN DE MÉTRICAS
// ==========================================

/// Actualiza las métricas del procesador.
pub fn refresh(system: &mut System) {
    system.refresh_cpu_all();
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
pub fn get_usage_per_core(system: &System) -> Vec<f32> {
    system.cpus().iter().map(|cpu| cpu.usage()).collect()
}

/// Obtiene las frecuencias reportadas en MHz.
pub fn get_frequencies(system: &System) -> Vec<u64> {
    system.cpus().iter().map(|cpu| cpu.frequency()).collect()
}
