use crate::dashboard::{speed, ACCENT};
use crate::stats::Stats;
use eframe::egui::{self, RichText};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Default)]
pub struct Info {
    wifi: Option<String>,
    interfaces: Vec<(String, String, String)>, // name, state, addresses
}

pub type Shared = Arc<Mutex<Info>>;

fn run(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

pub fn start() -> Shared {
    let shared = Shared::default();
    let output = shared.clone();

    std::thread::spawn(move || loop {
        let wifi = run("nmcli", &["-t", "-f", "ACTIVE,SSID", "dev", "wifi", "list", "--rescan", "no"])
            .lines()
            .find_map(|l| l.strip_prefix("yes:").map(str::to_string));

        let interfaces = run("ip", &["-brief", "address"])
            .lines()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                let name = parts.next()?.to_string();
                let state = parts.next()?.to_string();
                let addresses = parts.collect::<Vec<_>>().join("\n");
                (name != "lo" && !name.starts_with("veth")).then_some((name, state, addresses))
            })
            .collect();

        *output.lock().unwrap() = Info { wifi, interfaces };
        std::thread::sleep(Duration::from_secs(5));
    });

    shared
}

pub fn show(ui: &mut egui::Ui, info: &Info, stats: &Stats) {
    ui.heading(info.wifi.as_deref().unwrap_or("Wi-Fi not connected"));
    ui.label(
        RichText::new(format!("↓ {}    ↑ {}", speed(stats.down), speed(stats.up)))
            .monospace()
            .color(ACCENT),
    );
    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        for (name, state, addresses) in &info.interfaces {
            ui.label(RichText::new(format!("{name}  ({state})")).strong());
            ui.label(RichText::new(addresses).monospace().size(12.0));
            ui.add_space(8.0);
        }
    });
}
