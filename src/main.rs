mod dashboard;

use dashboard::Stats;
use eframe::egui;
use std::time::Duration;

const CLOSED: egui::Vec2 = egui::vec2(240.0, 56.0);
const OPEN: egui::Vec2 = egui::vec2(460.0, 520.0);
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
            .with_inner_size(CLOSED)
            .with_position([24.0, 64.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top(),
        ..Default::default()
    };

    eframe::run_native(
        "Desktop Monitor",
        options,
        Box::new(|_cc| Ok(Box::new(Widget::default()))),
    )
}

#[derive(Default)]
struct Widget {
    open: bool,
    left_at: Option<f64>,
    size: egui::Vec2,
    tab: usize,
}

impl eframe::App for Widget {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (inside, now, escape) = ctx.input(|i| {
            (
                i.pointer.latest_pos().is_some(),
                i.time,
                i.key_pressed(egui::Key::Escape),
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

        // About 30 fps while open, 1 fps while collapsed
        let frame_time = if self.open { 33 } else { 1000 };
        ctx.request_repaint_after(Duration::from_millis(frame_time));

        let stats = Stats::fake(now);

        let panel = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(10, 13, 28, 235))
            .stroke(egui::Stroke::new(1.5, stats.edge_color()))
            .corner_radius(egui::lerp(27.0..=24.0, eased))
            .inner_margin(12);

        egui::CentralPanel::default().frame(panel).show(ui, |ui| {
            ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(225, 232, 250));
            ui.visuals_mut().selection.bg_fill = dashboard::CYAN.gamma_multiply(0.3);

            if t < 0.9 {
                ui.centered_and_justified(|ui| {
                    let text = format!(
                        "CPU {:.0}%   RAM {:.0}%   BAT {:.0}%",
                        stats.cpu * 100.0,
                        stats.ram * 100.0,
                        stats.battery * 100.0
                    );
                    ui.label(egui::RichText::new(text).monospace().size(13.0));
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

            if self.tab == 0 {
                dashboard::overview(ui, &stats);
            } else {
                ui.heading(TABS[self.tab]);
                ui.label("Coming soon");
            }
        });
    }
}
