use crate::stats::Stats;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Stroke};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const CYAN: Color32 = Color32::from_rgb(0, 220, 235);
const VIOLET: Color32 = Color32::from_rgb(160, 120, 255);
const GREEN: Color32 = Color32::from_rgb(70, 230, 150);
const AMBER: Color32 = Color32::from_rgb(255, 190, 70);
const RED: Color32 = Color32::from_rgb(255, 80, 90);
const MUTED: Color32 = Color32::from_rgb(130, 142, 170);

pub fn edge_color(cpu: f32) -> Color32 {
    let heat = ((cpu - 0.6) / 0.35).clamp(0.0, 1.0);
    CYAN.lerp_to_gamma(RED, heat)
}

pub fn percent(value: Option<f32>) -> String {
    value.map_or("N/A".into(), |v| format!("{:.0}%", v * 100.0))
}

pub fn speed(bytes: f64) -> String {
    if bytes >= 1_000_000.0 {
        format!("{:.1} MB/s", bytes / 1_000_000.0)
    } else {
        format!("{:.0} KB/s", bytes / 1_000.0)
    }
}

fn arc(painter: &egui::Painter, center: Pos2, radius: f32, value: f32, color: Color32) {
    let points = |fraction: f32| -> Vec<Pos2> {
        (0..=90)
            .map(|i| {
                let a = -FRAC_PI_2 + TAU * fraction * i as f32 / 90.0;
                center + vec2(a.cos(), a.sin()) * radius
            })
            .collect()
    };

    let track = Color32::from_white_alpha(14);
    painter.add(egui::Shape::line(points(1.0), Stroke::new(10.0, track)));
    for (width, strength) in [(22.0, 0.07), (16.0, 0.14), (10.0, 1.0)] {
        let stroke = Stroke::new(width, color.gamma_multiply(strength));
        painter.add(egui::Shape::line(points(value), stroke));
    }
}

pub fn overview(ui: &mut egui::Ui, stats: &Stats) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), 260.0), egui::Sense::hover());
    let painter = ui.painter();
    let c = rect.center();

    arc(painter, c, 110.0, stats.cpu, edge_color(stats.cpu));
    arc(painter, c, 84.0, stats.ram, VIOLET);

    painter.text(
        pos2(c.x, c.y - 10.0),
        Align2::CENTER_CENTER,
        format!("{:.0}%", stats.cpu * 100.0),
        FontId::monospace(38.0),
        Color32::WHITE,
    );
    painter.text(
        pos2(c.x, c.y + 24.0),
        Align2::CENTER_CENTER,
        "CPU",
        FontId::proportional(14.0),
        MUTED,
    );

    ui.add_space(14.0);
    ui.columns(3, |cols| {
        card(&mut cols[0], "RAM", format!("{:.0}%", stats.ram * 100.0), VIOLET);
        card(&mut cols[1], "DOWNLOAD", speed(stats.down), GREEN);
        card(&mut cols[2], "BATTERY", percent(stats.battery), AMBER);
    });
    ui.add_space(10.0);
    ui.colored_label(MUTED, format!("Upload {}", speed(stats.up)));
}

pub fn storage(ui: &mut egui::Ui, stats: &Stats) {
    const GIB: f64 = 1_073_741_824.0;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for disk in &stats.disks {
            let fraction = disk.used as f32 / disk.total.max(1) as f32;
            ui.label(&disk.mount);
            ui.add(
                egui::ProgressBar::new(fraction)
                    .fill(CYAN.gamma_multiply(0.5))
                    .text(format!(
                        "{:.1} of {:.1} GiB",
                        disk.used as f64 / GIB,
                        disk.total as f64 / GIB
                    )),
            );
            ui.add_space(10.0);
        }
    });
}

fn card(ui: &mut egui::Ui, title: &str, value: String, color: Color32) {
    egui::Frame::new()
        .fill(Color32::from_white_alpha(10))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.45)))
        .corner_radius(14)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(title).color(MUTED).size(11.0));
            ui.label(egui::RichText::new(value).color(color).monospace().size(16.0));
        });
}
