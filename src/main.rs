use eframe::egui;

fn main() -> eframe::Result {
    // Force XWayland so GNOME lets us position the window and keep it on top.
    // Safe here: no other threads exist yet.
    unsafe {
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::remove_var("WAYLAND_SOCKET");
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([240.0, 56.0])
            .with_position([24.0, 64.0])
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_always_on_top(),
        ..Default::default()
    };

    eframe::run_native(
        "Desktop Monitor",
        options,
        Box::new(|_cc| Ok(Box::new(Widget))),
    )
}

struct Widget;

impl eframe::App for Widget {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4] // transparent corners
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let pill = egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(12, 16, 32, 230))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 200, 220)))
            .corner_radius(27);

        egui::CentralPanel::default().frame(pill).show(ui, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(
                    egui::RichText::new("◉  SYSTEM MONITOR")
                        .color(egui::Color32::WHITE)
                        .strong(),
                );
            });
        });
    }
}
