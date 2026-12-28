use eframe::egui;
use std::time::Duration;

const CLOSED: egui::Vec2 = egui::vec2(240.0, 56.0);
const OPEN: egui::Vec2 = egui::vec2(460.0, 520.0);
const CLOSE_DELAY: f64 = 0.5;
const TABS: [&str; 6] = ["Overview", "Performance", "Storage", "Network", "Devices", "Processes"];

fn main() -> eframe::Result {
    // Force XWayland so GNOME lets us position the window and keep it on top.
    // Safe here: no other threads exist yet.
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

        // Hover logic with a delayed collapse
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

        // Smooth 200 ms animation
        let t = ctx.animate_bool_with_time(egui::Id::new("expand"), self.open, 0.2);
        let eased = t * t * (3.0 - 2.0 * t);
        let size = CLOSED + (OPEN - CLOSED) * eased;
        if size != self.size {
            self.size = size;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }

        let panel = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(12, 16, 32, 230))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 200, 220)))
            .corner_radius(egui::lerp(27.0..=22.0, eased))
            .inner_margin(12);

        egui::CentralPanel::default().frame(panel).show(ui, |ui| {
            if t < 0.9 {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        egui::RichText::new("◉  SYSTEM MONITOR")
                            .color(egui::Color32::WHITE)
                            .strong(),
                    );
                });
                return;
            }

            ui.horizontal_wrapped(|ui| {
                for (index, name) in TABS.iter().enumerate() {
                    ui.selectable_value(&mut self.tab, index, *name);
                }
            });
            ui.separator();
            ui.add_space(12.0);
            ui.heading(TABS[self.tab]);
            ui.label("Coming soon");
        });
    }
}
