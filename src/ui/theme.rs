use egui::{Color32, Frame, RichText, Ui};

pub const BG: Color32 = Color32::from_rgb(12, 15, 20);
pub const CPU: Color32 = Color32::from_rgb(96, 165, 250);
pub const RAM: Color32 = Color32::from_rgb(192, 132, 252);
pub const GPU: Color32 = Color32::from_rgb(52, 211, 153);
pub const VRAM: Color32 = Color32::from_rgb(251, 191, 36);
pub const TEMP: Color32 = Color32::from_rgb(251, 146, 60);
pub const TEXT: Color32 = Color32::from_rgb(243, 244, 246);
pub const MUTED: Color32 = Color32::from_rgb(156, 163, 175);
pub const LINE: Color32 = Color32::from_rgb(44, 54, 70);

pub fn text(value: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(value).size(size).color(color)
}

pub fn card(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(Color32::from_rgb(23, 28, 36))
        .stroke((1.0, LINE))
        .corner_radius(12)
        .inner_margin(15)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            contents(ui);
        });
}

pub fn title(ui: &mut Ui, name: &str, color: Color32) {
    ui.horizontal(|ui| {
        let (mark, _) = ui.allocate_exact_size(egui::vec2(4.0, 15.0), egui::Sense::hover());
        ui.painter().rect_filled(mark, 2, color);
        ui.label(text(name, 15.0, TEXT).strong());
    });
}

pub fn pair(ui: &mut Ui, left: RichText, right: RichText) {
    ui.horizontal(|ui| {
        let width = ui.available_width();
        ui.allocate_ui_with_layout(
            egui::vec2(width * 0.40, 18.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.add(egui::Label::new(left.clone()).truncate())
                    .on_hover_text(left);
            },
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(right);
        });
    });
}
