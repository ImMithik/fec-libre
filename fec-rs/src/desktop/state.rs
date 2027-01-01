// SPDX-License-Identifier: CECILL-2.1
use super::worker::{Job, Outcome};
use crate::{Diagnostic, Encoding, Options, Profile, Report, Severity};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct State {
    pub path: Option<PathBuf>,
    pub profile: Profile,
    pub encoding: Encoding,
    pub report: Option<Box<Report>>,
    pub message: Option<String>,
    pub cancelling: bool,
    job: Option<Job>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            path: None,
            profile: Profile::BIC,
            encoding: Encoding::Utf8,
            report: None,
            message: None,
            cancelling: false,
            job: None,
        }
    }
}
impl State {
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }
    pub fn select(&mut self, paths: Vec<PathBuf>) -> bool {
        if self.busy() {
            self.message = Some("Une analyse est en cours. Attendez sa fin ou annulez-la.".into());
            return false;
        }
        if paths.len() != 1 {
            self.message = Some("Déposez un seul fichier FEC à la fois.".into());
            return false;
        }
        let path = paths.into_iter().next().unwrap();
        match fs::metadata(&path) {
            Ok(meta) if meta.is_file() => {}
            _ => {
                self.message = Some("Choisissez un fichier lisible, et non un dossier.".into());
                return false;
            }
        }
        self.path = Some(path);
        self.report = None;
        self.message = None;
        true
    }
    pub fn settings_changed(&mut self) {
        self.report = None;
        self.message = Some(
            "Réglages modifiés. Cliquez sur Analyser le FEC pour obtenir un nouveau bilan.".into(),
        );
    }
    pub fn start(&mut self) {
        if self.busy() {
            return;
        }
        let Some(path) = self.path.clone() else {
            return;
        };
        self.report = None;
        self.message = None;
        self.cancelling = false;
        let options = Options {
            profile: self.profile,
            encoding: self.encoding,
            max_diagnostics: 10_000,
            ..Options::default()
        };
        match Job::spawn(path, options) {
            Ok(job) => self.job = Some(job),
            Err(e) => self.message = Some(format!("Impossible de démarrer l’analyse : {e}")),
        }
    }
    pub fn cancel(&mut self) {
        if let Some(job) = &self.job {
            job.cancel();
            self.cancelling = true;
        }
    }
    pub fn poll(&mut self) -> bool {
        let outcome = self.job.as_ref().and_then(Job::poll);
        let Some(outcome) = outcome else {
            return false;
        };
        self.job = None;
        // A cancellation click wins even if a finished result was already queued.
        if self.cancelling {
            self.report = None;
            self.message = Some("Analyse annulée. Vous pouvez choisir un autre fichier.".into());
        } else {
            match outcome {
                Outcome::Report(report) => {
                    self.report = Some(report);
                    self.message = None;
                }
                Outcome::Cancelled => self.message = Some("Analyse annulée.".into()),
                Outcome::Failed(message) => self.message = Some(message),
            }
        }
        self.cancelling = false;
        true
    }
    pub fn reset(&mut self) {
        if self.busy() {
            return;
        }
        self.path = None;
        self.report = None;
        self.message = None;
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Errors,
    Warnings,
    Information,
}
impl Filter {
    pub fn matches(self, d: &Diagnostic) -> bool {
        match self {
            Self::All => true,
            Self::Errors => d.severity == Severity::Error,
            Self::Warnings => d.severity == Severity::Warning,
            Self::Information => d.severity == Severity::Info,
        }
    }
}
pub fn matches(d: &Diagnostic, filter: Filter, query: &str) -> bool {
    filter.matches(d)
        && (query.is_empty()
            || format!(
                "{} {} {} {}",
                d.line.map(|n| n.to_string()).unwrap_or_default(),
                d.field.as_deref().unwrap_or(""),
                d.code,
                d.message
            )
            .to_lowercase()
            .contains(query))
}
pub fn profile_label(profile: Profile) -> &'static str {
    match profile {
        Profile::BIC => "BIC / IS",
        Profile::COM => "BNC / BA · Commerciale",
        Profile::BAT => "BA · Trésorerie",
        Profile::BNCT => "BNC · Trésorerie",
    }
}
pub fn encoding_label(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Utf8 => "UTF-8",
        Encoding::Windows1252 => "Windows-1252",
        Encoding::Iso885915 => "ISO-8859-15 (Latin-9)",
    }
}
/// Export into a new file only: never truncate the source, a symlink, or an existing report.
/// The save dialog may confirm replacement, but this operation deliberately declines it.
pub fn export_new(path: &Path, report: &Report, json: bool) -> Result<(), String> {
    use std::io::Write;
    let bytes = if json {
        serde_json::to_vec_pretty(report).map_err(|e| e.to_string())?
    } else {
        report.text().into_bytes()
    };
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| {
            format!("Rapport non enregistré : {e}. Choisissez un nouveau nom de fichier.")
        })?;
    file.write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("Écriture incomplète du rapport : {e}"))
}
