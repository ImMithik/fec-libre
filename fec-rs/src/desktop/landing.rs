// SPDX-License-Identifier: CECILL-2.1
use super::{theme, view::DesktopApp};
use eframe::egui::{self, Color32, RichText};
impl DesktopApp {
    pub(super) fn empty(&mut self, ui: &mut egui::Ui) {
        ui.add_space(16.0);
        ui.label(
            RichText::new("VOTRE COMPTABILITÉ, PLUS CLAIRE")
                .size(11.0)
                .color(theme::BLUE),
        );
        ui.add_space(8.0);
        ui.heading("Vérifiez votre fichier comptable.");
        ui.label(
            RichText::new("Un bilan clair, avec les anomalies et les lignes concernées.")
                .color(theme::MUTED),
        );
        ui.add_space(28.0);
        let hover = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        egui::Frame::new()
            .fill(if hover {
                Color32::from_rgb(235, 236, 255)
            } else {
                Color32::WHITE
            })
            .stroke(egui::Stroke::new(
                if hover { 2.0_f32 } else { 1.0_f32 },
                theme::BLUE,
            ))
            .corner_radius(16)
            .inner_margin(32)
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width()).max(0.0));
                ui.vertical_centered(|ui| {
                    ui.add_space(18.0);
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(64.0, 72.0), egui::Sense::hover());
                    let painter = ui.painter();
                    painter.rect_filled(rect, 12, Color32::from_rgb(235, 236, 255));
                    let paper = rect.shrink2(egui::vec2(17.0, 12.0));
                    painter.rect_stroke(
                        paper,
                        3,
                        egui::Stroke::new(1.8_f32, theme::BLUE),
                        egui::StrokeKind::Inside,
                    );
                    for y in [26.0, 34.0, 42.0] {
                        painter.line_segment(
                            [
                                rect.min + egui::vec2(24.0, y),
                                rect.min + egui::vec2(40.0, y),
                            ],
                            egui::Stroke::new(1.5_f32, theme::BLUE),
                        );
                    }
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(if self.state.path.is_some() {
                            "Votre fichier est prêt à être analysé"
                        } else {
                            "Déposez votre FEC ici"
                        })
                        .size(20.0)
                        .strong(),
                    );
                    ui.label(RichText::new("Un fichier FEC texte ou XML").color(theme::MUTED));
                    ui.add_space(14.0);
                    if ui
                        .add(theme::primary(if self.state.path.is_some() {
                            "Analyser le FEC"
                        } else {
                            "Choisir un fichier…"
                        }))
                        .clicked()
                    {
                        if self.state.path.is_some() {
                            self.state.start();
                        } else {
                            self.browse();
                        }
                    }
                    ui.add_space(18.0);
                });
            });
        ui.add_space(24.0);
        ui.label(RichText::new("Comment ça marche").strong());
        ui.label("1. Choisissez le profil de votre comptabilité.");
        ui.label("2. Déposez le fichier exporté par votre logiciel.");
        ui.label("3. Consultez les erreurs, puis corrigez votre export à la source.");
    }
    pub(super) fn loading(&self, ui: &mut egui::Ui) {
        ui.add_space(90.0);
        ui.vertical_centered(|ui| {
            ui.add(egui::Spinner::new().size(36.0).color(theme::BLUE));
            ui.add_space(20.0);
            ui.heading(if self.state.cancelling {
                "Annulation en cours…"
            } else {
                "Lecture et vérification du FEC…"
            });
            ui.label(
                RichText::new("La fenêtre reste disponible. Votre fichier n’est pas modifié.")
                    .color(theme::MUTED),
            );
        });
    }
}
