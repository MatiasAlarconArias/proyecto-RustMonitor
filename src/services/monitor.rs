use crate::collectors::{cpu, disk, gpu, memory, network, process, temperature};
use crate::models::metrics::{CpuInfo, SystemMetrics};
use std::sync::Arc;
use std::time::{Duration, Instant};
use sysinfo::{Components, Disks, Gpus, Networks, System};

struct Timer {
    next: Instant,
    interval: Duration,
}

impl Timer {
    fn new(start: Instant, seconds: u64) -> Self {
        let interval = Duration::from_secs(seconds);
        Self {
            next: start + interval,
            interval,
        }
    }

    fn due(&mut self, now: Instant) -> bool {
        if now < self.next {
            return false;
        }
        self.next = now + self.interval;
        true
    }
}

pub struct SystemMonitor {
    rank_apps: bool,
    system: System,
    disks: Option<Disks>,
    components: Option<Components>,
    gpus: Option<Gpus>,
    nvml: Option<nvml_wrapper::Nvml>,
    networks: Option<Networks>,
    last_network: Instant,
    pub info: CpuInfo,
    metrics: SystemMetrics,
    cpu_timer: Timer,
    ram_timer: Timer,
    gpu_timer: Timer,
    network_timer: Timer,
    frequency_timer: Timer,
    temperature_timer: Timer,
    process_timer: Timer,
    disk_timer: Timer,
}

impl SystemMonitor {
    pub fn new() -> Result<Self, sysinfo::Error> {
        Self::initialize(true)
    }

    pub fn for_dashboard() -> Result<Self, sysinfo::Error> {
        Self::initialize(false)
    }

    fn initialize(include_disks_and_network: bool) -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;
        cpu::refresh(&mut system);
        let info = cpu::info(&system);
        process::refresh(&mut system, false);
        let disks = include_disks_and_network
            .then(Disks::new)
            .and_then(Result::ok);
        let components = Components::new().ok();
        let gpus = Gpus::new_with_refreshed_list().ok();
        let networks = include_disks_and_network
            .then(Networks::new_with_refreshed_list)
            .and_then(Result::ok);
        let start = Instant::now();
        let mut monitor = Self {
            rank_apps: !include_disks_and_network,
            system,
            info,
            disks,
            components,
            gpus,
            nvml: if include_disks_and_network {
                None
            } else {
                gpu::init_nvml()
            },
            networks,
            last_network: start,
            metrics: SystemMetrics::default(),
            cpu_timer: Timer::new(start, 1),
            ram_timer: Timer::new(start, 1),
            gpu_timer: Timer::new(start, 1),
            network_timer: Timer::new(start, 1),
            frequency_timer: Timer::new(start, 2),
            temperature_timer: Timer::new(start, 2),
            process_timer: Timer::new(start, 3),
            disk_timer: Timer::new(start, 30),
        };
        monitor.update_disks();
        monitor.update_temperatures();
        cpu::refresh_frequencies(
            &mut monitor.system,
            &mut monitor.metrics.cpu.frequencies_mhz,
        );
        Ok(monitor)
    }

    pub fn next_update(&self) -> Instant {
        // Todos los intervalos son múltiplos del segundo de CPU.
        self.cpu_timer.next
    }

    pub fn update(&mut self) -> &SystemMetrics {
        let now = Instant::now();
        if self.cpu_timer.due(now) {
            cpu::refresh(&mut self.system);
            self.metrics.cpu.usage_percent = cpu::get_usage(&self.system);
            let cores = &mut self.metrics.cpu.logical_percent;
            cores.clear();
            cores.extend(cpu::get_usage_per_core(&self.system));
        }
        if self.ram_timer.due(now) {
            memory::refresh(&mut self.system);
            self.metrics.memory.available_gib = memory::get_available_gib(&self.system);
            self.metrics.memory.used_gib = memory::get_used_gib(&self.system);
            self.metrics.memory.total_gib = memory::get_total_gib(&self.system);
        }
        if let Some(list) = &mut self.networks
            && self.network_timer.due(now)
        {
            network::refresh(list);
            let sampled = Instant::now();
            self.metrics.networks.clear();
            self.metrics
                .networks
                .extend(network::get_traffic(list, sampled - self.last_network));
            self.last_network = sampled;
        }
        if self.gpu_timer.due(now)
            && let Some(list) = &mut self.gpus
        {
            gpu::refresh(list);
            self.metrics.gpus.clear();
            self.metrics
                .gpus
                .extend(gpu::get_usage(list, self.nvml.as_ref()));
        }
        if self.frequency_timer.due(now) {
            cpu::refresh_frequencies(&mut self.system, &mut self.metrics.cpu.frequencies_mhz);
        }
        if self.temperature_timer.due(now) {
            self.update_temperatures();
        }
        if self.process_timer.due(now) {
            process::refresh(&mut self.system, self.rank_apps);
            self.metrics.top_cpu = Arc::new(
                process::get_top_cpu(&self.system, 5)
                    .into_iter()
                    .map(process::metrics)
                    .collect(),
            );
            if self.rank_apps {
                self.metrics.top_ram = Arc::new(process::get_top_ram(&self.system, 5));
            }
        }
        if self.disks.is_some() && self.disk_timer.due(now) {
            self.update_disks();
        }
        &self.metrics
    }

    fn update_disks(&mut self) {
        if let Some(list) = &mut self.disks {
            disk::refresh(list);
            self.metrics.disks = Arc::new(disk::get_usage(list).collect());
        }
    }

    fn update_temperatures(&mut self) {
        if let Some(list) = &mut self.components {
            temperature::refresh(list);
            self.metrics.sensor_time = Some(Instant::now());
            self.metrics.temperatures_c = Arc::new(
                temperature::get_temperatures(list)
                    .map(|(name, c)| (name.to_owned(), c))
                    .collect(),
            );
        }
    }
}

#[test]
fn dashboard_skips_network_and_disk_sampling() {
    let mut monitor = SystemMonitor::for_dashboard().unwrap();
    assert!(monitor.networks.is_none());
    assert!(monitor.disks.is_none());
    let due = Instant::now();
    monitor.network_timer.next = due;
    monitor.disk_timer.next = due;
    let metrics = monitor.update();
    assert!(metrics.networks.is_empty() && metrics.disks.is_empty());
    assert_eq!(monitor.network_timer.next, due);
    assert_eq!(monitor.disk_timer.next, due);
}

#[test]
fn timers_skip_missed_samples() {
    let start = Instant::now();
    let mut timer = Timer::new(start, 3);
    assert!(!timer.due(start + Duration::from_secs(2)));
    assert!(timer.due(start + Duration::from_secs(3)));
    let late = start + Duration::from_secs(10);
    assert!(timer.due(late));
    assert!(!timer.due(late));
    assert_eq!(timer.next, late + Duration::from_secs(3));
}
