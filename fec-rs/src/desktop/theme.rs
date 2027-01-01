// SPDX-License-Identifier: CECILL-2.1
use eframe::egui::{self, Color32, FontId, RichText, Stroke, TextStyle};
pub const INK: Color32 = Color32::from_rgb(28, 29, 47);
pub const MUTED: Color32 = Color32::from_rgb(94, 96, 114);
pub const BLUE: Color32 = Color32::from_rgb(0, 0, 145);
pub const SUCCESS: Color32 = Color32::from_rgb(24, 92, 77);
pub const BG: Color32 = Color32::from_rgb(246, 247, 251);
pub const BORDER: Color32 = Color32::from_rgb(222, 224, 234);
pub const RED: Color32 = Color32::from_rgb(157, 43, 39);
pub const AMBER: Color32 = Color32::from_rgb(126, 79, 10);
pub fn configure(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "inter".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/Inter.ttf")).into(),
    );
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "inter".into());
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.override_text_color = None;
    style.visuals.widgets.noninteractive.fg_stroke.color = INK;
    style.visuals.panel_fill = BG;
    for widget in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
    ] {
        widget.corner_radius = egui::CornerRadius::same(8);
        widget.bg_fill = Color32::WHITE;
        widget.weak_bg_fill = Color32::WHITE;
        widget.bg_stroke = Stroke::new(1.0_f32, BORDER);
        widget.fg_stroke.color = INK;
    }
    style.visuals.widgets.noninteractive.bg_stroke.color = BORDER;
    style.visuals.window_fill = Color32::WHITE;
    style.visuals.extreme_bg_color = Color32::WHITE;
    style.visuals.faint_bg_color = Color32::from_rgb(240, 244, 240);
    style.visuals.selection.bg_fill = BLUE;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    style.visuals.widgets.active.bg_stroke = Stroke::new(2.0_f32, BLUE);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.5_f32, BLUE);
    style.spacing.item_spacing = egui::vec2(8.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 9.0);
    style.spacing.interact_size.y = 34.0;
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::proportional(28.0));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(15.0));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(14.0));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(12.0));
    ctx.set_style(style);
}
pub fn caption(text: impl Into<String>) -> RichText {
    RichText::new(text).size(12.0).color(MUTED)
}
pub fn primary(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(Color32::WHITE).strong())
        .fill(BLUE)
        .min_size(egui::vec2(180.0, 42.0))
}
