use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use sysinfo::{Disks, Networks, System};

#[derive(Clone, Default)]
pub struct Disk {
    pub mount: String,
    pub used: u64,
    pub total: u64,
}

// The last 60 readings, oldest first
#[derive(Clone, Default)]
pub struct History {
    pub cpu: Vec<f32>,
    pub ram: Vec<f32>,
    pub down: Vec<f32>,
}

#[derive(Clone, Default)]
pub struct Stats {
    pub cpu: f32,  // 0.0 to 1.0
    pub ram: f32,  // 0.0 to 1.0
    pub down: f64, // bytes per second
    pub up: f64,   // bytes per second
    pub battery: Option<f32>,
    pub disks: Vec<Disk>,
    pub history: History,
    pub sampled_at: Option<Instant>,
}

pub type Shared = Arc<Mutex<Stats>>;

fn push(list: &mut Vec<f32>, value: f32) {
    list.push(value);
    if list.len() > 60 {
        list.remove(0);
    }
}

pub fn start() -> Shared {
    let shared = Shared::default();
    let output = shared.clone();

    std::thread::spawn(move || {
        let mut system = System::new().expect("system info unavailable");
        let mut networks = Networks::new_with_refreshed_list().expect("network info unavailable");
        let mut disks = Disks::new_with_refreshed_list().expect("disk info unavailable");
        let mut history = History::default();
        let mut last = Instant::now();
        system.refresh_cpu_usage();

        loop {
            std::thread::sleep(Duration::from_secs(1));
            system.refresh_cpu_usage();
            system.refresh_memory();
            networks.refresh(true);
            disks.refresh(true);

            let seconds = last.elapsed().as_secs_f64();
            last = Instant::now();

            let (mut down, mut up) = (0, 0);
            for (name, data) in &networks {
                let name = name.to_string_lossy();
                // Skip loopback and virtual interfaces
                if name == "lo" || ["veth", "docker", "br-", "virbr"].iter().any(|p| name.starts_with(p)) {
                    continue;
                }
                down += data.received();
                up += data.transmitted();
            }

            let disk_list = disks
                .iter()
                .filter(|d| !d.mount_point().starts_with("/snap"))
                .map(|d| Disk {
                    mount: d.mount_point().display().to_string(),
                    used: d.total_space().saturating_sub(d.available_space()),
                    total: d.total_space(),
                })
                .collect();

            let cpu = system.global_cpu_usage() / 100.0;
            let ram = system.used_memory() as f32 / system.total_memory().max(1) as f32;
            let down = down as f64 / seconds;

            push(&mut history.cpu, cpu);
            push(&mut history.ram, ram);
            push(&mut history.down, down as f32);

            *output.lock().unwrap() = Stats {
                cpu,
                ram,
                down,
                up: up as f64 / seconds,
                battery: battery(),
                disks: disk_list,
                history: history.clone(),
                sampled_at: Some(last),
            };
        }
    });

    shared
}

fn battery() -> Option<f32> {
    let supplies = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in supplies.flatten() {
        if entry.file_name().to_string_lossy().starts_with("BAT") {
            let text = std::fs::read_to_string(entry.path().join("capacity")).ok()?;
            return text.trim().parse::<f32>().ok().map(|v| v / 100.0);
        }
    }
    None
}
