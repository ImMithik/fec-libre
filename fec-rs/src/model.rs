// SPDX-License-Identifier: CECILL-2.1
use serde::Serialize;
use std::collections::BTreeMap;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Profile {
    BIC,
    COM,
    BAT,
    BNCT,
}
impl FromStr for Profile {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "BIC" => Ok(Self::BIC),
            "COM" => Ok(Self::COM),
            "BAT" => Ok(Self::BAT),
            "BNCT" => Ok(Self::BNCT),
            _ => Err("Profil attendu : BIC, COM, BAT ou BNCT.".into()),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Encoding {
    #[serde(rename = "utf-8")]
    Utf8,
    #[serde(rename = "windows-1252")]
    Windows1252,
    #[serde(rename = "iso-8859-15")]
    Iso885915,
}
impl FromStr for Encoding {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "utf-8" => Ok(Self::Utf8),
            "windows-1252" => Ok(Self::Windows1252),
            "iso-8859-15" => Ok(Self::Iso885915),
            _ => Err("Encodage attendu : utf-8, windows-1252 ou iso-8859-15.".into()),
        }
    }
}
#[derive(Debug, Clone)]
pub struct Options {
    pub profile: Profile,
    pub encoding: Encoding,
    pub max_diagnostics: usize,
    pub max_line_bytes: usize,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            profile: Profile::BIC,
            encoding: Encoding::Utf8,
            max_diagnostics: 100,
            max_line_bytes: 1024 * 1024,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
    Info,
}
#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub line: Option<u64>,
    pub field: Option<String>,
    pub message: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    NoErrorsDetected,
    ErrorsDetected,
    Incomplete,
}
#[derive(Debug, Clone, Default, Serialize)]
pub struct Totals {
    pub debit: Option<String>,
    pub credit: Option<String>,
    pub balanced: Option<bool>,
}
#[derive(Debug, Clone, Serialize)]
pub struct AccountingSummary {
    pub status: String,
    pub entries_checked: u64,
    pub lettering_groups_checked: u64,
    pub chronology_dates_checked: u64,
    pub reason: Option<String>,
}
impl AccountingSummary {
    pub fn text(&self) -> String {
        let title = match self.status.as_str() {
            "completed" => "Contrôles comptables effectués",
            "partial" => "Contrôles comptables partiels",
            "unavailable" => "Contrôles comptables indisponibles",
            _ => "Contrôles comptables non effectués",
        };
        let mut text = format!(
            "{title} : {} écriture(s), {} groupe(s) de lettrage, {} date(s) de validation.",
            self.entries_checked, self.lettering_groups_checked, self.chronology_dates_checked
        );
        if let Some(reason) = &self.reason {
            text.push(' ');
            text.push_str(reason);
        }
        text
    }
}
impl Default for AccountingSummary {
    fn default() -> Self {
        Self {
            status: "not_run".into(),
            entries_checked: 0,
            lettering_groups_checked: 0,
            chronology_dates_checked: 0,
            reason: None,
        }
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub report_schema: u32,
    pub tool_version: String,
    pub rule_set: String,
    pub file: String,
    pub profile: Profile,
    pub encoding: Encoding,
    pub delimiter: Option<String>,
    pub format: String,
    pub xml_encoding: Option<String>,
    pub xml_schema: Option<String>,
    pub status: Status,
    pub analysis_complete: bool,
    pub data_lines: u64,
    pub errors: u64,
    pub warnings: u64,
    pub information: u64,
    pub counts_by_code: BTreeMap<String, u64>,
    pub diagnostics: Vec<Diagnostic>,
    pub diagnostics_omitted: u64,
    pub totals: Totals,
    pub accounting: AccountingSummary,
    pub scope: String,
    #[serde(skip)]
    max_diagnostics: usize,
}
impl Report {
    pub(crate) fn new(file: &str, options: &Options) -> Self {
        Self { report_schema: 1, tool_version: env!("CARGO_PKG_VERSION").into(),
            rule_set: "texte-coherence-0.4".into(), file: file.into(), profile: options.profile,
            encoding: options.encoding, delimiter: None, format: "text".into(), xml_encoding: None, xml_schema: None, status: Status::NoErrorsDetected,
            analysis_complete: true, data_lines: 0, errors: 0, warnings: 0, information: 0,
            counts_by_code: BTreeMap::new(), diagnostics: Vec::new(), diagnostics_omitted: 0,
            totals: Totals::default(), accounting: AccountingSummary::default(), max_diagnostics: options.max_diagnostics,
            scope: "Prototype indépendant : contrôles de structure et de valeurs des FEC texte depuis 2013. Ce rapport n’est ni une attestation de conformité fiscale ni une validation DGFiP. Équilibre par écriture, chronologie de validation et lettrage contrôlés selon le périmètre documenté ; audit comptable exhaustif non couvert.".into() }
    }
    pub(crate) fn add(
        &mut self,
        code: &str,
        severity: Severity,
        line: Option<u64>,
        field: Option<&str>,
        message: impl Into<String>,
    ) {
        match severity {
            Severity::Error => self.errors += 1,
            Severity::Warning => self.warnings += 1,
            Severity::Info => self.information += 1,
        }
        *self.counts_by_code.entry(code.into()).or_default() += 1;
        if self.diagnostics.len() < self.max_diagnostics {
            self.diagnostics.push(Diagnostic {
                code: code.into(),
                severity,
                line,
                field: field.map(|x| x.chars().take(80).collect()),
                message: message.into(),
            });
        } else {
            self.diagnostics_omitted += 1;
        }
    }
    pub(crate) fn merge_diagnostics(&mut self, other: Self) {
        self.errors += other.errors;
        self.warnings += other.warnings;
        self.information += other.information;
        for (code, count) in other.counts_by_code {
            *self.counts_by_code.entry(code).or_default() += count;
        }
        self.diagnostics_omitted += other.diagnostics_omitted;
        for diagnostic in other.diagnostics {
            if self.diagnostics.len() < self.max_diagnostics {
                self.diagnostics.push(diagnostic);
            } else {
                self.diagnostics_omitted += 1;
            }
        }
    }
    pub(crate) fn incomplete(&mut self, code: &str, line: Option<u64>, message: impl Into<String>) {
        self.analysis_complete = false;
        self.add(code, Severity::Error, line, None, message);
    }
    pub(crate) fn finish(mut self) -> Self {
        self.status = if !self.analysis_complete {
            Status::Incomplete
        } else if self.errors > 0 {
            Status::ErrorsDetected
        } else {
            Status::NoErrorsDetected
        };
        if !self.analysis_complete {
            self.totals = Totals::default();
        }
        self
    }
    pub fn exit_code(&self) -> u8 {
        match self.status {
            Status::NoErrorsDetected => 0,
            Status::ErrorsDetected => 1,
            Status::Incomplete => 2,
        }
    }
    pub fn text(&self) -> String {
        use std::fmt::Write;
        let title = match self.status {
            Status::NoErrorsDetected => "Aucune erreur détectée dans le périmètre couvert",
            Status::ErrorsDetected => "Erreurs détectées",
            Status::Incomplete => "Analyse incomplète",
        };
        let mut out = format!(
            "FEC Libre {} — {}\nFichier : {}\nProfil : {:?} · {} lignes de données\n{} erreur(s), {} alerte(s), {} information(s)\n\n",
            self.tool_version,
            title,
            self.file.escape_debug(),
            self.profile,
            self.data_lines,
            self.errors,
            self.warnings,
            self.information
        );
        if let Some(schema) = &self.xml_schema {
            let _ = writeln!(
                out,
                "Format XML · Schéma : {schema} · Encodage : {}\n",
                self.xml_encoding.as_deref().unwrap_or("indéterminé")
            );
        }
        for d in &self.diagnostics {
            let severity = match d.severity {
                Severity::Error => "ERREUR",
                Severity::Warning => "ALERTE",
                Severity::Info => "INFO",
            };
            let location = d.line.map(|x| format!(" · ligne {x}")).unwrap_or_default();
            let field = d
                .field
                .as_ref()
                .map(|x| format!(" · {}", x.escape_debug()))
                .unwrap_or_default();
            let _ = writeln!(
                out,
                "[{severity}] {}{location}{field} : {}",
                d.code, d.message
            );
        }
        if self.diagnostics_omitted > 0 {
            let _ = writeln!(
                out,
                "{} diagnostic(s) supplémentaire(s) comptés, non affichés.",
                self.diagnostics_omitted
            );
        }
        if let (Some(d), Some(c)) = (&self.totals.debit, &self.totals.credit) {
            let _ = writeln!(out, "\nTotaux exacts — débit : {d} ; crédit : {c}");
        } else {
            out.push_str("\nTotaux indisponibles : données monétaires ou analyse incomplètes.\n");
        }
        let _ = writeln!(out, "\n{}", self.accounting.text());
        let _ = writeln!(out, "\n{}", self.scope);
        out
    }
}
