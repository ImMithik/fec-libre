// SPDX-License-Identifier: CECILL-2.1
use clap::{Parser, ValueEnum};
use fec_libre::{Encoding, Options, Profile, analyze_path};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};
#[derive(Debug, Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
}
#[derive(Parser)]
#[command(
    name = "fec-libre",
    version,
    about = "Vérifie localement un FEC texte ou XML. Prototype indépendant, sans attestation de conformité fiscale."
)]
struct Args {
    /// Fichier à analyser (lecture seule)
    file: PathBuf,
    /// BIC/IS, COM (BNC/BA commercial), BAT (BA trésorerie), BNCT (BNC trésorerie)
    #[arg(long, default_value = "BIC")]
    profile: Profile,
    /// utf-8, windows-1252 ou iso-8859-15 ; aucun changement automatique
    #[arg(long, default_value = "utf-8")]
    encoding: Encoding,
    /// Format du rapport écrit sur la sortie standard
    #[arg(long,value_enum,default_value_t=Format::Text)]
    format: Format,
    /// Nombre maximal de diagnostics détaillés ; les compteurs restent exacts
    #[arg(long, default_value_t = 100)]
    max_diagnostics: usize,
    /// Taille maximale d’une ligne en octets
    #[arg(long, default_value_t = 1_048_576)]
    max_line_bytes: usize,
}
fn main() -> ExitCode {
    let args = Args::parse();
    let options = Options {
        profile: args.profile,
        encoding: args.encoding,
        max_diagnostics: args.max_diagnostics,
        max_line_bytes: args.max_line_bytes,
    };
    let report = analyze_path(&args.file, &options);
    let output = match args.format {
        Format::Text => report.text(),
        Format::Json => match serde_json::to_string_pretty(&report) {
            Ok(s) => s + "\n",
            Err(e) => {
                eprintln!("Impossible de produire le rapport : {e}");
                return ExitCode::from(2);
            }
        },
    };
    if let Err(e) = io::stdout().lock().write_all(output.as_bytes()) {
        eprintln!("Impossible d’écrire le rapport : {e}");
        return ExitCode::from(2);
    }
    ExitCode::from(report.exit_code())
}
