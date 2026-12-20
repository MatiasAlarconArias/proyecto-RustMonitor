use crate::models::metrics::{ApplicationMemory, ProcessMetrics};
use std::{collections::HashMap, ffi::OsStr, path::Path};
use sysinfo::{Process, ProcessRefreshKind, ProcessesToUpdate, System};

pub fn refresh(system: &mut System, rank_apps: bool) {
    let mut kind = ProcessRefreshKind::nothing().with_cpu().with_memory();
    if rank_apps {
        kind = kind.with_exe(sysinfo::UpdateKind::OnlyIfNotSet);
    }
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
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

struct Entry<'a> {
    pid: u32,
    parent: Option<u32>,
    started: u64,
    exe: Option<&'a Path>,
    name: &'a OsStr,
    bytes: u64,
}

pub fn get_top_ram(system: &System, limit: usize) -> Vec<ApplicationMemory> {
    rank(
        system.processes().values().map(|p| Entry {
            pid: p.pid().as_u32(),
            parent: p.parent().map(|id| id.as_u32()),
            started: p.start_time(),
            exe: p.exe(),
            name: p.name(),
            bytes: p.memory(),
        }),
        limit,
    )
}

fn rank<'a>(entries: impl Iterator<Item = Entry<'a>>, limit: usize) -> Vec<ApplicationMemory> {
    let all: HashMap<_, _> = entries.map(|p| (p.pid, p)).collect();
    let mut groups = HashMap::new();
    for p in all.values() {
        let mut root = p;
        if let Some(path) = p.exe.filter(|path| path.is_absolute()) {
            // Limitar la cadena ante ciclos o PID reutilizados.
            for _ in 0..32 {
                let Some(parent) = root.parent.and_then(|id| all.get(&id)) else {
                    break;
                };
                if parent.exe != Some(path) || parent.started == 0 || parent.started > root.started
                {
                    break;
                }
                root = parent;
            }
        }
        let (bytes, count) = groups.entry(root.pid).or_insert((0u64, 0usize));
        *bytes = bytes.saturating_add(p.bytes);
        *count += 1;
    }
    let mut rows: Vec<_> = groups.into_iter().collect();
    let key = |&(pid, (bytes, _)): &(u32, (u64, usize))| (std::cmp::Reverse(bytes), pid);
    if rows.len() > limit {
        rows.select_nth_unstable_by_key(limit, key);
        rows.truncate(limit);
    }
    rows.sort_unstable_by_key(key);
    rows.into_iter()
        .map(|(pid, (bytes, processes))| ApplicationMemory {
            name: all[&pid].name.to_string_lossy().into_owned(),
            processes,
            memory_gib: super::to_gib(bytes),
        })
        .collect()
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
    refresh(&mut system, true);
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
    refresh(&mut system, true);
    let mut all: Vec<_> = system.processes().values().map(|p| p.memory()).collect();
    all.sort_unstable_by_key(|v| std::cmp::Reverse(*v));
    let rows = rank(
        system.processes().values().map(|p| Entry {
            pid: p.pid().as_u32(),
            parent: None,
            started: 1,
            exe: None,
            name: p.name(),
            bytes: p.memory(),
        }),
        5,
    );
    assert!(
        rows.iter()
            .map(|p| p.memory_gib)
            .eq(all.into_iter().take(5).map(super::to_gib))
    );
}

#[test]
fn groups_before_limiting_and_keeps_uncertain_entries_separate() {
    let app = std::env::current_exe().unwrap();
    let other = app.with_file_name("other.exe");
    let entry = |pid, parent, started, exe, bytes| Entry {
        pid,
        parent,
        started,
        exe,
        name: OsStr::new("same.exe"),
        bytes,
    };
    let entries = || {
        [
            entry(1, None, 2, Some(app.as_path()), 4),
            entry(2, Some(1), 3, Some(app.as_path()), 4),
            entry(3, Some(2), 4, Some(app.as_path()), 4),
            entry(4, Some(1), 3, Some(other.as_path()), 10),
            entry(5, Some(1), 3, None, 9),
            entry(6, Some(1), 1, Some(app.as_path()), 8),
            entry(7, None, 3, Some(app.as_path()), 7),
            entry(8, None, 3, None, 6),
        ]
        .into_iter()
    };
    let rows = rank(entries(), 5);
    assert_eq!(rows[0].processes, 3);
    assert!(
        rows.iter()
            .map(|r| r.memory_gib)
            .eq([12, 10, 9, 8, 7].map(super::to_gib))
    );
    assert!(rank(entries(), 0).is_empty());
}
