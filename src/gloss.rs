use eframe::egui::{self, Color32, CornerRadius};

pub fn apply(ui: &mut egui::Ui, radius: u8) {
    let visuals = ui.visuals_mut();
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
    ] {
        widget.corner_radius = 8.into();
    }

    let rect = ui.clip_rect();
    let corners = CornerRadius { nw: 0, ne: 0, sw: radius, se: radius };
    let shine = (rect.height() * 0.5).min(150.0);

    for i in 1..=24 {
        let mut clip = rect;
        clip.max.y = rect.min.y + shine * i as f32 / 24.0;
        ui.painter()
            .with_clip_rect(clip)
            .rect_filled(rect, corners, Color32::from_white_alpha(1));
    }
}
