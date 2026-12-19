use crate::models::metrics::ProcessMetrics;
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
    let compare = |a: &&Process, b: &&Process| {
        b.cpu_usage()
            .total_cmp(&a.cpu_usage())
            .then(a.pid().cmp(&b.pid()))
    };
    top(system, limit, compare)
}

pub fn get_top_ram(system: &System, limit: usize) -> Vec<&Process> {
    top(system, limit, |a, b| {
        b.memory().cmp(&a.memory()).then(a.pid().cmp(&b.pid()))
    })
}

fn top(
    system: &System,
    limit: usize,
    compare: impl Fn(&&Process, &&Process) -> std::cmp::Ordering,
) -> Vec<&Process> {
    let mut processes: Vec<_> = system.processes().values().collect();
    if limit < processes.len() {
        processes.select_nth_unstable_by(limit, &compare);
        processes.truncate(limit);
    }
    processes.sort_unstable_by(compare);
    processes
}

pub fn metrics(process: &Process) -> ProcessMetrics {
    ProcessMetrics {
        pid: process.pid().as_u32(),
        name: process.name().to_string_lossy().into_owned(),
        cpu_percent: process.cpu_usage(),
        memory_gib: super::to_gib(process.memory()),
    }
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
    let all = get_top_cpu(&system, usize::MAX);
    assert!(
        top.iter()
            .map(|p| p.pid())
            .eq(all.iter().take(3).map(|p| p.pid()))
    );
    assert!(get_top_cpu(&system, 0).is_empty());
}

#[test]
fn top_ram_matches_full_ranking() {
    let mut system = System::new().unwrap();
    refresh(&mut system);
    let mut all: Vec<_> = system.processes().values().collect();
    all.sort_by_key(|p| (std::cmp::Reverse(p.memory()), p.pid()));
    assert!(
        get_top_ram(&system, 5)
            .iter()
            .map(|p| p.pid())
            .eq(all.iter().take(5).map(|p| p.pid()))
    );
}
