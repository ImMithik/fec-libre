// SPDX-License-Identifier: CECILL-2.1
use super::{
    state::{self, Filter, State},
    theme,
};
use eframe::egui::{self, Color32};
use std::{path::PathBuf, time::Duration};

#[derive(Default)]
pub struct DesktopApp {
    pub(super) state: State,
    pub(super) filter: Filter,
    pub(super) query: String,
    pub(super) page: usize,
}
impl DesktopApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::configure(&cc.egui_ctx);
        let mut app = Self::default();
        // Optional path supports OS "open with" / command-line launch; no automatic demo data.
        if let Some(path) = std::env::args_os()
            .nth(1)
            .filter(|a| !a.to_string_lossy().starts_with('-'))
        {
            app.open(vec![PathBuf::from(path)]);
        }
        app
    }
    fn open(&mut self, paths: Vec<PathBuf>) {
        if self.state.select(paths) {
            self.filter = Filter::All;
            self.query.clear();
            self.page = 0;
            self.state.start();
        }
    }
    pub(super) fn browse(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Choisir un fichier FEC")
            .pick_file()
        {
            self.open(vec![path]);
        }
    }
    pub(super) fn export(&mut self, json: bool) {
        let Some(report) = &self.state.report else {
            return;
        };
        let extension = if json { "json" } else { "txt" };
        let name = format!("rapport-fec.{}", extension);
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Enregistrer le rapport sous un nouveau nom")
            .set_file_name(name)
            .add_filter("Rapport", &[extension])
            .save_file()
        {
            self.state.message = Some(match state::export_new(&path, report, json) {
                Ok(()) => format!("Rapport enregistré : {}", path.display()),
                Err(message) => message,
            });
        }
    }
}
impl DesktopApp {
    pub(super) fn draw(&mut self, ctx: &egui::Context) {
        self.state.poll();
        if self.state.busy() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty() {
            let paths: Vec<_> = dropped.iter().filter_map(|f| f.path.clone()).collect();
            if paths.len() != dropped.len() {
                self.state.message=Some("Ce dépôt ne contient pas un fichier local accessible. Utilisez Choisir un fichier.".into());
            } else {
                self.open(paths);
            }
        }
        if !self.state.busy()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O))
        {
            self.browse();
        }
        self.top(ctx);
        egui::TopBottomPanel::bottom("scope").frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(egui::Margin::symmetric(24,12))).show(ctx,|ui| {
            ui.label(theme::caption("Contrôles de structure et de valeurs. Ce bilan n’est pas une attestation de conformité fiscale ni une validation DGFiP."));
        });
        self.sidebar(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(28))
            .show(ctx, |ui| {
                if let Some(message) = self.state.message.clone() {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(236, 240, 235))
                        .corner_radius(6)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(&message);
                                if ui.small_button("Fermer").clicked() {
                                    self.state.message = None;
                                }
                            });
                        });
                    ui.add_space(12.0);
                }
                if self.state.busy() {
                    self.loading(ui);
                } else if self.state.report.is_some() {
                    egui::ScrollArea::vertical()
                        .id_salt("report")
                        .show(ui, |ui| self.results(ui));
                } else {
                    egui::ScrollArea::vertical().show(ui, |ui| self.empty(ui));
                }
            });
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("drop_overlay"),
            ));
            let rect = ctx.content_rect();
            painter.rect_filled(rect, 0, Color32::from_black_alpha(170));
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                if self.state.busy() {
                    "Attendez la fin de l’analyse avant de déposer un autre fichier"
                } else {
                    "Relâchez pour analyser votre FEC"
                },
                egui::FontId::proportional(24.0),
                Color32::WHITE,
            );
        }
    }
}

impl eframe::App for DesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.draw(ctx);
    }
}
