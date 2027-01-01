// SPDX-License-Identifier: CECILL-2.1
use super::{
    state::{encoding_label, profile_label},
    theme,
    view::DesktopApp,
};
use crate::{Encoding, Profile};
use eframe::egui::{self, Align, Color32, Layout, RichText};
impl DesktopApp {
    pub(super) fn top(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("brand")
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(24, 16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(theme::BLUE)
                        .corner_radius(6)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.label(RichText::new("F").size(21.0).strong().color(Color32::WHITE));
                        });
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("FEC Libre").size(23.0).strong());
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(48.0, 3.0), egui::Sense::hover());
                        for (i, color) in
                            [theme::BLUE, Color32::WHITE, Color32::from_rgb(225, 0, 15)]
                                .into_iter()
                                .enumerate()
                        {
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    rect.min + egui::vec2(i as f32 * 16.0, 0.0),
                                    egui::vec2(16.0, 3.0),
                                ),
                                0,
                                color,
                            );
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(theme::caption("Sur votre ordinateur · Aucun envoi"));
                    });
                });
            });
    }
    pub(super) fn sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("file_settings")
            .resizable(false)
            .exact_width(272.0)
            .frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(24))
            .show(ctx, |ui| {
                // Keep the scrollbar in its own gutter, clear of fields and buttons.
                ui.style_mut().spacing.scroll.floating = false;
                ui.style_mut().spacing.scroll.bar_width = 6.0;
                ui.style_mut().spacing.scroll.bar_inner_margin = 12.0;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(8.0);
                    ui.label(RichText::new("Votre fichier").size(17.0).strong());
                    ui.add_space(8.0);
                    if let Some(path) = &self.state.path {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    path.file_name().unwrap_or_default().to_string_lossy(),
                                )
                                .strong(),
                            )
                            .wrap(),
                        )
                        .on_hover_text(path.to_string_lossy());
                        ui.label(theme::caption("Le fichier original reste intact."));
                    } else {
                        ui.label(RichText::new("Aucun fichier sélectionné").color(theme::MUTED));
                    }
                    ui.add_space(4.0);
                    if ui
                        .add_enabled(
                            !self.state.busy(),
                            egui::Button::new("Choisir un fichier…")
                                .min_size(egui::vec2(ui.available_width(), 38.0)),
                        )
                        .clicked()
                    {
                        self.browse();
                    }
                    ui.add_space(22.0);
                    ui.separator();
                    ui.add_space(16.0);
                    ui.label(RichText::new("Réglages de l’analyse").strong());
                    ui.add_space(8.0);
                    let before = (self.state.profile, self.state.encoding);
                    ui.add_enabled_ui(!self.state.busy(), |ui| {
                        let label = ui.label("Profil comptable");
                        egui::ComboBox::from_id_salt("profile")
                            .width(ui.available_width())
                            .selected_text(profile_label(self.state.profile))
                            .show_ui(ui, |ui| {
                                for profile in
                                    [Profile::BIC, Profile::COM, Profile::BAT, Profile::BNCT]
                                {
                                    ui.selectable_value(
                                        &mut self.state.profile,
                                        profile,
                                        profile_label(profile),
                                    );
                                }
                            })
                            .response
                            .labelled_by(label.id);
                        ui.add_space(8.0);
                        let label = ui.label("Encodage du fichier texte");
                        egui::ComboBox::from_id_salt("encoding")
                            .width(ui.available_width())
                            .selected_text(encoding_label(self.state.encoding))
                            .show_ui(ui, |ui| {
                                for encoding in
                                    [Encoding::Utf8, Encoding::Windows1252, Encoding::Iso885915]
                                {
                                    ui.selectable_value(
                                        &mut self.state.encoding,
                                        encoding,
                                        encoding_label(encoding),
                                    );
                                }
                            })
                            .response
                            .labelled_by(label.id);
                        ui.label(theme::caption(
                            "Texte : gardez UTF-8 sauf indication contraire. XML : encodage lu automatiquement.",
                        ));
                    });
                    if before != (self.state.profile, self.state.encoding) {
                        self.state.settings_changed();
                        self.page = 0;
                    }
                    ui.add_space(20.0);
                    if self.state.busy() {
                        if ui
                            .add_enabled(
                                !self.state.cancelling,
                                egui::Button::new("Annuler l’analyse")
                                    .min_size(egui::vec2(ui.available_width(), 42.0)),
                            )
                            .clicked()
                        {
                            self.state.cancel();
                        }
                    } else if ui
                        .add_enabled(
                            self.state.path.is_some(),
                            theme::primary("Analyser le FEC")
                                .min_size(egui::vec2(ui.available_width(), 42.0)),
                        )
                        .clicked()
                    {
                        self.page = 0;
                        self.state.start();
                    }
                    if self.state.path.is_some()
                        && !self.state.busy()
                        && ui.button("Retirer le fichier").clicked()
                    {
                        self.state.reset();
                    }
                    ui.add_space(28.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(theme::caption("FEC texte et XML · Depuis 2013"));
                    ui.label(theme::caption(
                        "XML : schéma du profil choisi, limite de 64 Mio.",
                    ));
                    ui.add_space(12.0);
                    ui.label(theme::caption(format!(
                        "Version {} · Projet indépendant",
                        env!("CARGO_PKG_VERSION")
                    )));
                });
            });
    }
}
