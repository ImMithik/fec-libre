// SPDX-License-Identifier: CECILL-2.1
use super::{
    state::{self, Filter, encoding_label, profile_label},
    theme,
    view::DesktopApp,
};
use crate::{Severity, Status};
use eframe::egui::{self, Color32, RichText};
const PAGE: usize = 50;
impl DesktopApp {
    pub(super) fn results(&mut self, ui: &mut egui::Ui) {
        let mut export = None;
        let report = self.state.report.as_ref().unwrap();
        let (title, color, tint) = match report.status {
            Status::Incomplete => (
                "Analyse incomplète",
                theme::AMBER,
                Color32::from_rgb(255, 244, 221),
            ),
            Status::ErrorsDetected => (
                "Des corrections sont nécessaires",
                theme::RED,
                Color32::from_rgb(253, 238, 233),
            ),
            Status::NoErrorsDetected if report.warnings > 0 => (
                "Analyse terminée avec alertes",
                theme::AMBER,
                Color32::from_rgb(255, 244, 221),
            ),
            Status::NoErrorsDetected => (
                "Aucune erreur détectée",
                theme::SUCCESS,
                Color32::from_rgb(230, 242, 233),
            ),
        };
        ui.heading("Résultat de l’analyse");
        ui.label(theme::caption(format!(
            "{} · {} · {} lignes de données",
            profile_label(report.profile),
            report
                .xml_encoding
                .as_deref()
                .unwrap_or(encoding_label(report.encoding)),
            report.data_lines
        )));
        if let Some(schema) = &report.xml_schema {
            ui.label(theme::caption(format!("XML · Schéma : {schema}")));
        }
        ui.add_space(12.0);
        egui::Frame::new().fill(tint).corner_radius(8).inner_margin(16).show(ui,|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(title).size(20.0).strong().color(color));
            ui.label(match report.status {
                Status::Incomplete=>"Le fichier n’a pas pu être entièrement vérifié. Consultez les indications ci-dessous.",
                Status::ErrorsDetected=>"Corrigez les éléments signalés dans votre logiciel comptable, puis exportez un nouveau FEC.",
                Status::NoErrorsDetected=>"Dans les contrôles couverts par cette version. Les alertes éventuelles restent à examiner.",
            });
        });
        ui.add_space(8.0);
        ui.columns(3, |columns| {
            for (ui, (count, label, color)) in columns.iter_mut().zip([
                (report.errors, "Erreurs à corriger", theme::RED),
                (report.warnings, "Alertes à examiner", theme::AMBER),
                (report.information, "Informations", theme::MUTED),
            ]) {
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .corner_radius(10)
                    .inner_margin(14)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(RichText::new(count.to_string()).size(30.0).color(color));
                        ui.label(theme::caption(label));
                    });
            }
        });
        if let (Some(debit), Some(credit)) = (&report.totals.debit, &report.totals.credit) {
            ui.label(theme::caption(format!(
                "Cumuls — Débit : {debit}   ·   Crédit : {credit}"
            )));
        }
        ui.label(theme::caption(report.accounting.text()).color(
            if report.accounting.status == "completed" {
                theme::MUTED
            } else {
                theme::AMBER
            },
        ));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Enregistrer le rapport texte…").clicked() {
                export = Some(false);
            }
            if ui.button("Exporter en JSON…").clicked() {
                export = Some(true);
            }
            if ui.button("Copier le rapport").clicked() {
                ui.ctx().copy_text(report.text());
            }
        });
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);
        let previous = (self.filter, self.query.clone());
        ui.horizontal_wrapped(|ui| {
            for (filter, label) in [
                (Filter::All, "Tout"),
                (Filter::Errors, "Erreurs"),
                (Filter::Warnings, "Alertes"),
                (Filter::Information, "Informations"),
            ] {
                ui.selectable_value(&mut self.filter, filter, label);
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text("Rechercher une ligne, un champ ou un message…")
                .desired_width(f32::INFINITY),
        );
        if previous != (self.filter, self.query.clone()) {
            self.page = 0;
        }
        let query = self.query.to_lowercase();
        let found: Vec<_> = report
            .diagnostics
            .iter()
            .filter(|d| state::matches(d, self.filter, &query))
            .collect();
        let pages = found.len().div_ceil(PAGE).max(1);
        self.page = self.page.min(pages - 1);
        ui.horizontal_wrapped(|ui| {
            ui.label(theme::caption(format!(
                "{} diagnostic(s) affichable(s)",
                found.len()
            )));
            if ui
                .add_enabled(self.page > 0, egui::Button::new("Précédent"))
                .clicked()
            {
                self.page -= 1;
            }
            ui.label(theme::caption(format!("Page {} / {pages}", self.page + 1)));
            if ui
                .add_enabled(self.page + 1 < pages, egui::Button::new("Suivant"))
                .clicked()
            {
                self.page += 1;
            }
        });
        if report.diagnostics_omitted > 0 {
            ui.label(RichText::new(format!("{} autres diagnostics sont comptés mais non détaillés. Recherche et export portent sur les 10 000 premiers détails.",report.diagnostics_omitted)).size(12.0).color(theme::AMBER));
        }
        let width = ui.available_width();
        ui.scope(|ui| {
            if found.is_empty() {
                ui.add_space(24.0);
                ui.label(
                    if report.errors + report.warnings + report.information == 0 {
                        "Aucune anomalie à afficher dans le périmètre contrôlé."
                    } else {
                        "Aucun diagnostic ne correspond à ce filtre ou à cette recherche."
                    },
                );
            } else {
                for d in found.iter().skip(self.page * PAGE).take(PAGE) {
                    egui::Frame::new()
                        .fill(Color32::WHITE)
                        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                        .corner_radius(6)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.set_width((width - 28.0).max(0.0));
                            ui.horizontal_wrapped(|ui| {
                                let (label, color) = match d.severity {
                                    Severity::Error => ("ERREUR", theme::RED),
                                    Severity::Warning => ("ALERTE", theme::AMBER),
                                    Severity::Info => ("INFO", theme::MUTED),
                                };
                                ui.label(RichText::new(label).size(11.0).strong().color(color));
                                ui.label(
                                    RichText::new(
                                        d.line
                                            .map(|n| format!("Ligne {n}"))
                                            .unwrap_or("Fichier".into()),
                                    )
                                    .strong(),
                                );
                                if let Some(field) = &d.field {
                                    ui.label(RichText::new(field).monospace().size(13.0));
                                }
                            });
                            ui.add(egui::Label::new(&d.message).wrap().selectable(true));
                            ui.label(theme::caption(&d.code));
                        });
                }
            }
        });
        if let Some(json) = export {
            self.export(json);
        }
    }
}
