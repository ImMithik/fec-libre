// SPDX-License-Identifier: CECILL-2.1
// Adaptation of DGFiP's field/profile checks, with explicit corrections documented in docs/REGLES.md.
use crate::{Options, Report, Severity, Totals};
use crate::{
    input::{Lines, decode},
    profiles, values,
};
use bigdecimal::{BigDecimal, Zero};
use std::{
    collections::{HashMap, HashSet},
    io::BufRead,
    path::Path,
};

/// Analyze a read-only stream. `name` supplies the filename used for FEC naming checks.
pub fn analyze<R: BufRead>(reader: R, name: &str, options: &Options) -> Report {
    let mut r = Report::new(name, options);
    if options.max_line_bytes == 0 {
        r.incomplete(
            "CONFIG",
            None,
            "La taille maximale de ligne doit être positive.",
        );
        return r.finish();
    }
    let mut lines = Lines::new(reader, options.max_line_bytes);
    let raw = match lines.next() {
        Ok(Some(raw)) => raw,
        Ok(None) => {
            r.add(
                "FILE_EMPTY",
                Severity::Error,
                None,
                None,
                "Le fichier est vide.",
            );
            return r.finish();
        }
        Err(e) => {
            r.incomplete("INPUT_READ", Some(1), e.to_string());
            return r.finish();
        }
    };
    if raw.starts_with(&[0xff, 0xfe]) || raw.starts_with(&[0xfe, 0xff]) {
        r.incomplete(
            "ENCODING_UNSUPPORTED",
            Some(1),
            "UTF-16 n’est pas pris en charge dans cette version.",
        );
        return r.finish();
    }
    let raw = raw.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&raw);
    let header = match decode(raw, options.encoding) {
        Ok(s) => s,
        Err(e) => {
            r.incomplete("ENCODING", Some(1), e);
            return r.finish();
        }
    };
    if header.chars().any(|c| c.is_control() && c != '\t') {
        r.add(
            "CONTROL_CHARACTER",
            Severity::Error,
            Some(1),
            None,
            "L’en-tête contient un caractère de contrôle interdit.",
        );
        r.incomplete(
            "HEADER_UNREADABLE",
            Some(1),
            "Impossible d’interpréter l’en-tête.",
        );
        return r.finish();
    }
    check_filename(name, &mut r);
    if !r.analysis_complete {
        return r.finish();
    }
    let delimiter = match (header.contains('\t'), header.contains('|')) {
        (true, false) => '\t',
        (false, true) => '|',
        _ => {
            r.add(
                "DELIMITER",
                Severity::Error,
                Some(1),
                None,
                "Séparateur attendu : tabulation ou barre verticale, sans mélange dans l’en-tête.",
            );
            r.analysis_complete = false;
            return r.finish();
        }
    };
    r.delimiter = Some(
        if delimiter == '\t' {
            "tabulation"
        } else {
            "pipe"
        }
        .into(),
    );
    let columns: Vec<_> = header.split(delimiter).map(str::trim).collect();
    if columns.len() > 1024 {
        r.incomplete(
            "COLUMN_LIMIT",
            Some(1),
            "Plus de 1 024 colonnes : limite du prototype atteinte.",
        );
        return r.finish();
    }
    let keys: Vec<_> = columns.iter().map(|s| s.to_ascii_lowercase()).collect();
    let mut positions = HashMap::new();
    let mut reliable = true;
    for (i, key) in keys.iter().enumerate() {
        if key.is_empty() {
            r.add(
                "HEADER_EMPTY",
                Severity::Error,
                Some(1),
                None,
                format!("La colonne {} n’a pas de nom.", i + 1),
            );
            reliable = false;
        } else if positions.insert(key.as_str(), i).is_some() {
            r.add(
                "HEADER_DUPLICATE",
                Severity::Error,
                Some(1),
                Some(columns[i]),
                "Ce nom de colonne est présent plusieurs fois.",
            );
            reliable = false;
        }
    }
    let has = |field: &str| positions.contains_key(field.to_ascii_lowercase().as_str());
    let ms = has("Montant") || has("Sens");
    if ms && (has("Debit") || has("Credit")) {
        r.add(
            "AMOUNT_COLUMNS",
            Severity::Error,
            Some(1),
            None,
            "Utilisez soit Debit/Credit, soit Montant/Sens, sans mélanger les deux.",
        );
        reliable = false;
    }
    let expected: Vec<&str> = profiles::names(options.profile)
        .iter()
        .map(|&s| match (ms, s) {
            (true, "Debit") => "Montant",
            (true, "Credit") => "Sens",
            _ => s,
        })
        .collect();
    for field in &expected {
        if !has(field) {
            r.add(
                "COLUMN_MISSING",
                Severity::Error,
                Some(1),
                Some(field),
                "Cette colonne est requise, même lorsque ses valeurs peuvent être vides.",
            );
        }
    }
    if expected.iter().all(|s| has(s))
        && keys
            .iter()
            .take(expected.len())
            .map(String::as_str)
            .ne(expected
                .iter()
                .map(|s| s.to_ascii_lowercase())
                .collect::<Vec<_>>()
                .iter()
                .map(String::as_str))
    {
        r.add(
            "COLUMN_ORDER",
            Severity::Error,
            Some(1),
            None,
            "Les colonnes attendues doivent apparaître en premier, dans l’ordre du profil choisi.",
        );
    }
    let expected_keys: HashSet<_> = expected.iter().map(|s| s.to_ascii_lowercase()).collect();
    for (i, key) in keys.iter().enumerate() {
        if !key.is_empty() && !expected_keys.contains(key) {
            r.add(
                "COLUMN_EXTRA",
                Severity::Info,
                Some(1),
                Some(columns[i]),
                "Colonne supplémentaire : son contenu n’est pas contrôlé.",
            );
        }
    }
    let mut totals_ok = reliable
        && if ms {
            has("Montant") && has("Sens")
        } else {
            has("Debit") && has("Credit")
        };
    let mut debit = BigDecimal::zero();
    let mut credit = BigDecimal::zero();
    let mut checks = crate::accounting::Checks::new(options);
    if !reliable || expected.iter().any(|field| !has(field)) {
        checks.invalidate();
    }
    let mut line_no = 1;
    loop {
        let raw = match lines.next() {
            Ok(Some(raw)) => raw,
            Ok(None) => break,
            Err(e) => {
                r.incomplete("INPUT_READ", Some(line_no + 1), e.to_string());
                break;
            }
        };
        line_no += 1;
        r.data_lines += 1;
        let line = match decode(&raw, options.encoding) {
            Ok(s) => s,
            Err(e) => {
                r.incomplete("ENCODING", Some(line_no), e);
                totals_ok = false;
                checks.invalidate();
                continue;
            }
        };
        if line
            .chars()
            .any(|c| c.is_control() && !(c == '\t' && delimiter == '\t'))
        {
            r.add(
                "CONTROL_CHARACTER",
                Severity::Error,
                Some(line_no),
                None,
                "Caractère de contrôle inattendu dans la ligne.",
            );
            totals_ok = false;
            checks.invalidate();
            continue;
        }
        if line.trim().is_empty() {
            r.add(
                "ROW_EMPTY",
                Severity::Error,
                Some(line_no),
                None,
                "Ligne vide au milieu du fichier.",
            );
            totals_ok = false;
            checks.invalidate();
            continue;
        }
        let cells: Vec<_> = line.split(delimiter).map(str::trim).collect();
        if cells.len() != columns.len() {
            r.add(
                "COLUMN_COUNT",
                Severity::Error,
                Some(line_no),
                None,
                format!(
                    "{} champs trouvés ; {} attendus.",
                    cells.len(),
                    columns.len()
                ),
            );
            totals_ok = false;
            checks.invalidate();
            continue;
        }
        if !reliable {
            totals_ok = false;
            checks.invalidate();
            continue;
        }
        let cell = |field: &str| {
            positions
                .get(field.to_ascii_lowercase().as_str())
                .map(|&i| cells[i])
        };
        for &field in profiles::names(options.profile) {
            if matches!(field, "Debit" | "Credit") {
                continue;
            }
            let Some(value) = cell(field) else {
                continue;
            };
            if value.is_empty() {
                if profiles::required(options.profile, field) {
                    if profiles::is_date(field) {
                        checks.invalidate();
                    }
                    r.add(
                        "VALUE_REQUIRED",
                        Severity::Error,
                        Some(line_no),
                        Some(field),
                        "Une valeur est requise pour ce champ.",
                    );
                }
                continue;
            }
            if profiles::is_date(field) && !values::date(value) {
                checks.invalidate();
                r.add(
                    "DATE_INVALID",
                    Severity::Error,
                    Some(line_no),
                    Some(field),
                    "Date attendue : AAAAMMJJ, avec un jour réellement présent dans le calendrier.",
                );
            }
            if field == "CompteNum"
                && !value
                    .as_bytes()
                    .get(..3)
                    .is_some_and(|s| s.iter().all(u8::is_ascii_digit))
            {
                r.add(
                    "ACCOUNT_PREFIX",
                    Severity::Warning,
                    Some(line_no),
                    Some(field),
                    "Le numéro de compte devrait commencer par trois chiffres.",
                );
            }
            if field == "Montantdevise" {
                parse_amount(value, field, line_no, &mut r);
            }
        }
        let pair = if ms {
            match (cell("Montant"), cell("Sens")) {
                (Some(value), Some(sens)) => {
                    let amount = parse_amount(value, "Montant", line_no, &mut r);
                    match sens.to_ascii_uppercase().as_str() {
                        "D" | "+1" => amount.map(|v| (v, BigDecimal::zero())),
                        "C" | "-1" => amount.map(|v| (BigDecimal::zero(), v)),
                        _ => {
                            r.add(
                                "SENS_INVALID",
                                Severity::Error,
                                Some(line_no),
                                Some("Sens"),
                                "Valeurs attendues : D, C, +1 ou -1.",
                            );
                            None
                        }
                    }
                }
                _ => None,
            }
        } else {
            let d = cell("Debit").and_then(|v| parse_amount(v, "Debit", line_no, &mut r));
            let c = cell("Credit").and_then(|v| parse_amount(v, "Credit", line_no, &mut r));
            d.zip(c)
        };
        if let Some((d, c)) = pair {
            checks.push(crate::accounting::Row {
                line: line_no,
                journal: cell("JournalCode").unwrap_or(""),
                number: cell("EcritureNum").unwrap_or(""),
                date: cell("EcritureDate").and_then(|v| crate::accounting::day(v, false)),
                validated: cell("ValidDate").and_then(|v| crate::accounting::day(v, false)),
                chronology_scope: "",
                account: cell("CompteNum").unwrap_or(""),
                auxiliary: cell("CompAuxNum").unwrap_or(""),
                lettering: cell("EcritureLet").unwrap_or(""),
                lettering_date: cell("DateLet").and_then(|v| crate::accounting::day(v, false)),
                debit: &d,
                credit: &c,
            });
            if d.is_zero() == c.is_zero() {
                r.add(
                    "DEBIT_CREDIT",
                    Severity::Warning,
                    Some(line_no),
                    None,
                    "Un seul des deux montants débit/crédit devrait être non nul.",
                );
            }
            debit += d;
            credit += c;
        } else {
            totals_ok = false;
            checks.invalidate();
        }
    }
    if r.data_lines == 0 {
        r.add(
            "NO_DATA",
            Severity::Error,
            None,
            None,
            "L’en-tête n’est suivi d’aucune ligne de données.",
        );
        totals_ok = false;
    }
    if totals_ok {
        r.totals = Totals {
            debit: Some(debit.normalized().to_plain_string()),
            credit: Some(credit.normalized().to_plain_string()),
            balanced: Some(debit == credit),
        };
    }
    checks.finish(&mut r);
    r.finish()
}
fn parse_amount(value: &str, field: &str, line: u64, r: &mut Report) -> Option<BigDecimal> {
    match values::amount(value) {
        Ok(v) => Some(v),
        Err(values::AmountError::Syntax) => {
            r.add("AMOUNT_INVALID",Severity::Error,Some(line),Some(field),"Nombre attendu : chiffres, virgule décimale éventuelle et un signe initial éventuel ; aucun séparateur de milliers.");
            None
        }
        Err(values::AmountError::Limit) => {
            r.incomplete(
                "AMOUNT_LIMIT",
                Some(line),
                "Montant de plus de 128 caractères : limite technique du prototype atteinte.",
            );
            None
        }
    }
}
pub(crate) fn check_filename(name: &str, r: &mut Report) {
    let filename = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let b = filename.as_bytes();
    let shape = b.len() >= 20
        && b[..9].iter().all(u8::is_ascii_digit)
        && b[9..12].eq_ignore_ascii_case(b"FEC")
        && (b.len() == 20 || (b[20] == b'.' && b.len() > 21));
    let closing = if shape {
        std::str::from_utf8(&b[12..20])
            .ok()
            .filter(|s| values::date(s))
    } else {
        None
    };
    if let Some(closing) = closing {
        if closing[..4].parse::<u32>().unwrap_or(0) < 2013 {
            r.incomplete(
                "PERIOD_UNSUPPORTED",
                None,
                "Les exercices antérieurs à 2013 ne sont pas couverts par ce prototype.",
            );
        }
    } else {
        r.add("FILENAME",Severity::Error,None,None,"Nom attendu : neuf chiffres, FEC, une date de clôture AAAAMMJJ valide, puis une extension facultative.");
    }
}
