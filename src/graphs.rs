use crate::dashboard::ACCENT;
use crate::stats::Stats;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Stroke};
use std::time::Duration;

const SILVER: Color32 = Color32::from_rgb(226, 226, 231);
const GRAY: Color32 = Color32::from_rgb(150, 150, 155);

pub fn performance(ui: &mut egui::Ui, stats: &Stats) {
    // Redraw at about 30 fps only while this tab is visible
    ui.ctx().request_repaint_after(Duration::from_millis(33));

    let phase = stats
        .sampled_at
        .map_or(1.0, |t| t.elapsed().as_secs_f32().min(1.0));
    let history = &stats.history;
    let peak = history.down.iter().copied().fold(100_000.0, f32::max);

    let cpu = format!("CPU  {:.0}%", stats.cpu * 100.0);
    let ram = format!("RAM  {:.0}%", stats.ram * 100.0);
    let net = format!("DOWNLOAD  {:.0} KB/s", stats.down / 1000.0);

    graph(ui, &cpu, &history.cpu, 1.0, ACCENT, phase);
    graph(ui, &ram, &history.ram, 1.0, SILVER, phase);
    graph(ui, &net, &history.down, peak, GRAY, phase);
}

fn graph(ui: &mut egui::Ui, title: &str, data: &[f32], max: f32, color: Color32, phase: f32) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), 112.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 12.0, Color32::from_rgba_unmultiplied(124, 12, 30, 80));
    ui.painter().text(
        rect.min + vec2(10.0, 8.0),
        Align2::LEFT_TOP,
        title,
        FontId::monospace(13.0),
        color,
    );

    let plot = egui::Rect::from_min_max(rect.min + vec2(8.0, 30.0), rect.max - vec2(8.0, 8.0));
    let step = plot.width() / 58.0;
    let points: Vec<Pos2> = data
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let age = (data.len() - 1 - i) as f32;
            let x = plot.right() - (age + phase - 1.0) * step;
            let y = plot.bottom() - (value / max).clamp(0.0, 1.0) * plot.height();
            pos2(x, y)
        })
        .collect();

    let painter = ui.painter_at(plot.expand(3.0));

    // Gradient fill under the line
    let mut mesh = egui::Mesh::default();
    for (i, point) in points.iter().enumerate() {
        mesh.colored_vertex(*point, color.gamma_multiply(0.35));
        mesh.colored_vertex(pos2(point.x, plot.bottom()), Color32::TRANSPARENT);
        if i > 0 {
            let n = (i * 2) as u32;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n + 1, n);
        }
    }
    painter.add(egui::Shape::mesh(mesh));

    // Glow, then the bright line
    for (width, strength) in [(8.0, 0.12), (4.0, 0.25), (2.0, 1.0)] {
        let stroke = Stroke::new(width, color.gamma_multiply(strength));
        painter.add(egui::Shape::line(points.clone(), stroke));
    }
}
