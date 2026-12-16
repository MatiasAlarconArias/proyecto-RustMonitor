use std::path::Path;
use sysinfo::Disks;

pub struct DiskUsage<'a> {
    pub mount: &'a Path,
    pub used_gib: f64,
    pub total_gib: f64,
}

pub fn refresh(disks: &mut Disks) {
    disks.refresh(true);
}

pub fn get_usage(disks: &Disks) -> impl Iterator<Item = DiskUsage<'_>> {
    disks.iter().map(|disk| {
        let total = disk.total_space();
        DiskUsage {
            mount: disk.mount_point(),
            used_gib: super::to_gib(total.saturating_sub(disk.available_space())),
            total_gib: super::to_gib(total),
        }
    })
}
