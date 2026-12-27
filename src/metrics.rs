use sysinfo::{DiskRefreshKind, Disks, System};

pub struct Metrics {
    pub system: System,
    pub disks: Disks,
    pub host: String,
    pub os: String,
    pub cpu: Option<f32>,
    pub history: [u64; 60],
    pub uptime: u64,
}

impl Metrics {
    pub fn new() -> Self {
        let mut system = System::new();
        // CPU usage needs two samples separated in time.
        system.refresh_cpu_usage();
        system.refresh_memory();
        Self {
            system,
            disks: Disks::new_with_refreshed_list_specifics(
                DiskRefreshKind::nothing().with_storage(),
            ),
            host: System::host_name().unwrap_or_else(|| "Unknown host".into()),
            os: System::long_os_version().unwrap_or_else(|| std::env::consts::OS.into()),
            cpu: None,
            history: [0; 60],
            uptime: System::uptime(),
        }
    }

    pub fn refresh(&mut self) {
        self.system.refresh_cpu_usage();
        self.cpu = (!self.system.cpus().is_empty()).then(|| self.system.global_cpu_usage());
        if let Some(cpu) = self.cpu {
            self.history.rotate_left(1);
            self.history[self.history.len() - 1] = cpu.round().clamp(0.0, 100.0) as u64;
        }
        self.system.refresh_memory();
        self.uptime = System::uptime();
        self.disks
            .refresh_specifics(true, DiskRefreshKind::nothing().with_storage());
    }
}
