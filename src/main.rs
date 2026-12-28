mod dashboard;
mod devices;
mod gloss;
mod graphs;
mod network;
mod processes;
mod stats;

use eframe::egui;
use std::time::Duration;

const CLOSED: egui::Vec2 = egui::vec2(240.0, 32.0);
const OPEN: egui::Vec2 = egui::vec2(460.0, 520.0);
const BAR_HEIGHT: f32 = 32.0; // raise or lower to meet your top bar
const RIGHT_GAP: f32 = 8.0;
const CLOSE_DELAY: f64 = 0.5;
const TABS: [&str; 6] = ["Overview", "Performance", "Storage", "Network", "Devices", "Processes"];

fn main() -> eframe::Result {
    // Force XWayland. Safe here: no other threads exist yet.
    unsafe {
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::remove_var("WAYLAND_SOCKET");
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("desktop-monitor")
            .with_inner_size(CLOSED)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top(),
        ..Default::default()
    };

    eframe::run_native(
        "Desktop Monitor",
        options,
        Box::new(|_cc| {
            Ok(Box::new(Widget {
                stats: stats::start(),
                devices: devices::start(),
                network: network::start(),
                processes: processes::Panel::start(),
                ..Default::default()
            }))
        }),
    )
}

#[derive(Default)]
struct Widget {
    stats: stats::Shared,
    devices: devices::Shared,
    network: network::Shared,
    processes: processes::Panel,
    open: bool,
    left_at: Option<f64>,
    size: egui::Vec2,
    pos: egui::Pos2,
    tab: usize,
}

impl eframe::App for Widget {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (inside, now, escape, screen) = ctx.input(|i| {
            (
                i.pointer.latest_pos().is_some(),
                i.time,
                i.key_pressed(egui::Key::Escape),
                i.viewport().monitor_size,
            )
        });

        if escape {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        if inside {
            self.open = true;
            self.left_at = None;
        } else if self.open {
            let waited = now - *self.left_at.get_or_insert(now);
            if waited >= CLOSE_DELAY {
                self.open = false;
                self.left_at = None;
            } else {
                ctx.request_repaint_after(Duration::from_secs_f64(CLOSE_DELAY - waited));
            }
        }

        let t = ctx.animate_bool_with_time(egui::Id::new("expand"), self.open, 0.2);
        let eased = t * t * (3.0 - 2.0 * t);
        let size = CLOSED + (OPEN - CLOSED) * eased;
        if size != self.size {
            self.size = size;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }

        // Keep the right edge fixed under the status icons
        if let Some(screen) = screen {
            let pos = egui::pos2(screen.x - size.x - RIGHT_GAP, BAR_HEIGHT);
            if pos != self.pos {
                self.pos = pos;
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
            }
        }

        ctx.request_repaint_after(Duration::from_millis(500));

        let mut stats = self.stats.lock().unwrap().clone();
        stats.cpu = ctx.animate_value_with_time(egui::Id::new("cpu"), stats.cpu, 0.5);
        stats.ram = ctx.animate_value_with_time(egui::Id::new("ram"), stats.ram, 0.5);

        let radius = egui::lerp(14.0..=22.0, eased) as u8;
        let panel = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(18, 18, 22, 200))
            .corner_radius(egui::CornerRadius { nw: 0, ne: 0, sw: radius, se: radius })
            .inner_margin(if t < 0.9 { 4 } else { 12 });

        egui::CentralPanel::default().frame(panel).show(ui, |ui| {
            ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(245, 244, 242));
            ui.visuals_mut().selection.bg_fill = dashboard::ACCENT.gamma_multiply(0.3);
            gloss::apply(ui, radius);

            if t < 0.9 {
                ui.centered_and_justified(|ui| {
                    let text = format!(
                        "CPU {:.0}%   RAM {:.0}%   BAT {}",
                        stats.cpu * 100.0,
                        stats.ram * 100.0,
                        dashboard::percent(stats.battery)
                    );
                    ui.label(egui::RichText::new(text).monospace().size(12.0));
                });
                return;
            }

            ui.horizontal_wrapped(|ui| {
                for (index, name) in TABS.iter().enumerate() {
                    ui.selectable_value(&mut self.tab, index, *name);
                }
            });
            ui.separator();
            ui.add_space(8.0);

            match self.tab {
                0 => dashboard::overview(ui, &stats),
                1 => graphs::performance(ui, &stats),
                2 => dashboard::storage(ui, &stats),
                3 => network::show(ui, &self.network.lock().unwrap(), &stats),
                4 => devices::show(ui, &self.devices.lock().unwrap()),
                _ => self.processes.show(ui),
            }
        });
    }
}
