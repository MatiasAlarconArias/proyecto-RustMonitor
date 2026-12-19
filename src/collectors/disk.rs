use crate::models::metrics::DiskCapacity;
use sysinfo::{DiskRefreshKind, Disks};

pub fn refresh(disks: &mut Disks) {
    disks.refresh_specifics(true, DiskRefreshKind::nothing().with_storage());
}

pub fn get_usage(disks: &Disks) -> impl Iterator<Item = DiskCapacity> {
    disks.iter().map(|disk| {
        let total = disk.total_space();
        DiskCapacity {
            mount: disk.mount_point().to_owned(),
            used_gib: super::to_gib(total.saturating_sub(disk.available_space())),
            total_gib: super::to_gib(total),
        }
    })
}
