use sysinfo::{Process, ProcessRefreshKind, ProcessesToUpdate, System};

pub fn refresh(system: &mut System) {
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cpu().with_memory(),
    );
}

/// El porcentaje de CPU puede superar 100 si se usan varios núcleos.
pub fn get_top_cpu(system: &System, limit: usize) -> Vec<&Process> {
    let mut processes: Vec<_> = system.processes().values().collect();
    processes.sort_unstable_by(|a, b| {
        b.cpu_usage()
            .total_cmp(&a.cpu_usage())
            .then(a.pid().cmp(&b.pid()))
    });
    processes.truncate(limit);
    processes
}

#[test]
fn top_cpu_is_sorted_and_limited() {
    let mut system = System::new().unwrap();
    refresh(&mut system);
    let top = get_top_cpu(&system, 3);
    assert_eq!(top.len(), system.processes().len().min(3));
    assert!(
        top.windows(2)
            .all(|pair| pair[0].cpu_usage() >= pair[1].cpu_usage())
    );
    assert!(get_top_cpu(&system, 0).is_empty());
}
