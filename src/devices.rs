use eframe::egui::{self, vec2, Align2, Color32, FontId, Pos2, Stroke};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct Device {
    name: String,
    kind: String,
    battery: Option<f32>, // 0 to 100
}

pub type Shared = Arc<Mutex<Vec<Device>>>;

pub fn start() -> Shared {
    let shared = Shared::default();
    let output = shared.clone();

    std::thread::spawn(move || loop {
        let mut list = bluetooth();
        for device in upower() {
            match list.iter_mut().find(|d| d.name == device.name) {
                Some(found) => found.battery = found.battery.or(device.battery),
                None => list.push(device),
            }
        }
        list.extend(usb());
        *output.lock().unwrap() = list;
        std::thread::sleep(Duration::from_secs(5));
    });

    shared
}

fn run(args: &[&str]) -> String {
    // "timeout" stops a stuck command after 2 seconds
    Command::new("timeout")
        .arg("2")
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.trim().strip_prefix(key))
        .map(str::trim)
}

fn bluetooth() -> Vec<Device> {
    let mut list = Vec::new();
    for line in run(&["bluetoothctl", "devices", "Connected"]).lines() {
        let Some(rest) = line.strip_prefix("Device ") else { continue };
        let Some((mac, name)) = rest.split_once(' ') else { continue };
        let info = run(&["bluetoothctl", "info", mac]);
        let battery = field(&info, "Battery Percentage:")
            .and_then(|v| v.split('(').nth(1))
            .and_then(|v| v.trim_end_matches(')').parse().ok());
        let kind = field(&info, "Icon:").unwrap_or("device");
        list.push(Device {
            name: name.to_string(),
            kind: format!("Bluetooth {kind}"),
            battery,
        });
    }
    list
}

fn upower() -> Vec<Device> {
    let mut list = Vec::new();
    for block in run(&["upower", "-d"]).split("Device: ") {
        // Skip the laptop battery and charger
        if field(block, "power supply:") != Some("no") {
            continue;
        }
        let Some(name) = field(block, "model:") else { continue };
        let kind = block
            .lines()
            .find(|l| l.starts_with("  ") && !l.starts_with("   ") && !l.contains(':'))
            .map_or("device", str::trim);
        let battery = field(block, "percentage:")
            .filter(|v| !v.contains("ignored"))
            .and_then(|v| v.split('%').next())
            .and_then(|v| v.parse().ok());
        list.push(Device {
            name: name.to_string(),
            kind: kind.to_string(),
            battery,
        });
    }
    list
}

fn usb() -> Vec<Device> {
    let Ok(entries) = std::fs::read_dir("/sys/bus/usb/devices") else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for entry in entries.flatten() {
        let read = |file: &str| {
            std::fs::read_to_string(entry.path().join(file))
                .ok()
                .map(|s| s.trim().to_string())
        };
        // Class 09 is a hub
        if read("bDeviceClass").as_deref() == Some("09") {
            continue;
        }
        if let Some(name) = read("product") {
            list.push(Device { name, kind: "USB".into(), battery: None });
        }
    }
    list
}

pub fn show(ui: &mut egui::Ui, devices: &[Device]) {
    if devices.is_empty() {
        ui.label("Looking for devices...");
        return;
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        for device in devices {
            card(ui, device);
            ui.add_space(8.0);
        }
    });
}

fn card(ui: &mut egui::Ui, device: &Device) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(124, 12, 30, 80))
        .corner_radius(14)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ring(ui, device.battery);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(egui::RichText::new(&device.name).strong()).truncate());
                    ui.label(egui::RichText::new(&device.kind).size(11.0).weak());
                });
            });
        });
}

fn ring(ui: &mut egui::Ui, battery: Option<f32>) {
    let (rect, _) = ui.allocate_exact_size(vec2(46.0, 46.0), egui::Sense::hover());
    let painter = ui.painter();
    let center = rect.center();

    painter.circle_stroke(center, 20.0, Stroke::new(4.0, Color32::from_white_alpha(20)));

    if let Some(level) = battery {
        let color = if level <= 20.0 {
            Color32::from_rgb(238, 0, 41)
        } else {
            Color32::from_rgb(150, 150, 155)
        };
        let points: Vec<Pos2> = (0..=48)
            .map(|i| {
                let a = -FRAC_PI_2 + TAU * (level / 100.0) * i as f32 / 48.0;
                center + vec2(a.cos(), a.sin()) * 20.0
            })
            .collect();
        painter.add(egui::Shape::line(points, Stroke::new(4.0, color)));
    }

    let text = battery.map_or("N/A".to_string(), |v| format!("{v:.0}"));
    painter.text(center, Align2::CENTER_CENTER, text, FontId::monospace(12.0), Color32::WHITE);
}
