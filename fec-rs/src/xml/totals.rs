// SPDX-License-Identifier: CECILL-2.1
use super::{children, named};
use crate::accounting::{Checks, Row, day};
use crate::{Options, Report, Severity, Totals};
use bigdecimal::{BigDecimal, Zero};
use std::str::FromStr;
use uppsala::{Document, NodeId};
/// Traverse only the schema's accounting path, never similarly named extension nodes.
pub fn collect(
    doc: &Document<'_>,
    root: NodeId,
    mut reliable: bool,
    options: &Options,
    source: &str,
    report: &mut Report,
) {
    let schema_valid = reliable;
    let mut checks = Checks::new(options);
    if !reliable {
        checks.invalidate();
    }
    let mut starts = vec![0];
    starts.extend(
        source
            .bytes()
            .enumerate()
            .filter_map(|(i, b)| (b == b'\n').then_some(i + 1)),
    );
    let source_line = |n| {
        doc.node_range(n)
            .map(|range| starts.partition_point(|&p| p <= range.start) as u64)
            .unwrap_or(1)
    };
    let mut debit = BigDecimal::zero();
    let mut credit = BigDecimal::zero();
    for exercice in children(doc, root, "exercice") {
        for (journal_index, journal) in children(doc, exercice, "journal").enumerate() {
            if schema_valid
                && !super::content::required(
                    doc,
                    journal,
                    &["JournalCode", "JournalLib"],
                    options.profile,
                    &source_line,
                    report,
                )
            {
                checks.invalidate();
            }
            let journal_code = field(doc, journal, "JournalCode");
            let scope = format!("\0xml-journal-{journal_index}");
            let journal_key = if journal_code.is_empty() {
                &scope
            } else {
                &journal_code
            };
            for entry in children(doc, journal, "ecriture") {
                if schema_valid
                    && !super::content::required(
                        doc,
                        entry,
                        &[
                            "EcritureNum",
                            "EcritureDate",
                            "EcritureLib",
                            "PieceRef",
                            "PieceDate",
                            "ValidDate",
                        ],
                        options.profile,
                        &source_line,
                        report,
                    )
                {
                    checks.invalidate();
                }
                let number = field(doc, entry, "EcritureNum");
                let date = field(doc, entry, "EcritureDate");
                let validated = field(doc, entry, "ValidDate");
                let lettering = field(doc, entry, "EcritureLet");
                let lettered = field(doc, entry, "DateLet");
                for value in [&date, &validated, &lettered] {
                    if !value.is_empty() && day(value, true).is_none() {
                        checks.invalidate();
                    }
                }
                for line in children(doc, entry, "ligne") {
                    report.data_lines += 1;
                    if schema_valid {
                        if !super::content::required(
                            doc,
                            line,
                            &["CompteNum", "CompteLib"],
                            options.profile,
                            &source_line,
                            report,
                        ) {
                            checks.invalidate();
                        }
                        super::content::currency(doc, line, &source_line, report);
                    }
                    if !schema_valid {
                        continue;
                    }
                    let amount_node = doc.children_iter(line).find(|&n| {
                        ["Debit", "Credit", "Montant"]
                            .iter()
                            .any(|name| named(doc, n, name))
                    });
                    let Some(node) = amount_node else {
                        reliable = false;
                        checks.invalidate();
                        continue;
                    };
                    let value = doc.text_content_deep(node);
                    let value = value.trim();
                    // XSD floats allow scientific notation and non-finite values. Totals must
                    // remain exact and finite, with bounded decimal expansion.
                    let exponent = value.split_once(['e', 'E']).map(|(_, e)| e.parse::<i32>());
                    if value.len() > 128
                        || exponent.is_some_and(|e| e.is_err() || e.unwrap().unsigned_abs() > 1000)
                    {
                        report.incomplete("AMOUNT_LIMIT", Some(doc.node_line(node) as u64), "Montant XML trop long ou exposant supérieur à 1 000 : cumul interrompu.");
                        reliable = false;
                        checks.invalidate();
                        continue;
                    }
                    let amount = match BigDecimal::from_str(value) {
                        Ok(v) => v,
                        Err(_) => {
                            report.add("XML_NON_FINITE", Severity::Error, Some(source_line(node)), Some("Montant"), "Valeur monétaire non finie : nombre fini attendu, même si le schéma admet INF ou NaN. Les totaux ne sont pas calculables.");
                            reliable = false;
                            checks.invalidate();
                            continue;
                        }
                    };
                    if amount.is_zero() {
                        report.add(
                            "DEBIT_CREDIT",
                            Severity::Warning,
                            Some(source_line(node)),
                            Some("Debit/Credit"),
                            "Cette ligne a un débit et un crédit nuls.",
                        );
                    }
                    let is_debit = if named(doc, node, "Montant") {
                        let sens = children(doc, line, "Sens")
                            .next()
                            .map(|n| doc.text_content_deep(n))
                            .unwrap_or_default();
                        matches!(sens.as_str(), "D" | "d" | "+1")
                    } else {
                        named(doc, node, "Debit")
                    };
                    let zero = BigDecimal::zero();
                    let (d, c) = if is_debit {
                        (&amount, &zero)
                    } else {
                        (&zero, &amount)
                    };
                    let account = field(doc, line, "CompteNum");
                    let mut auxiliary = field(doc, line, "CompAuxNum");
                    if auxiliary.is_empty() {
                        auxiliary = field(doc, line, "CompteAuxNum");
                    }
                    checks.push(Row {
                        line: source_line(line),
                        journal: journal_key,
                        number: &number,
                        date: day(&date, true),
                        validated: day(&validated, true),
                        chronology_scope: journal_key,
                        account: &account,
                        auxiliary: &auxiliary,
                        lettering: &lettering,
                        lettering_date: day(&lettered, true),
                        debit: d,
                        credit: c,
                    });
                    debit += d;
                    credit += c;
                }
            }
        }
    }
    if report.data_lines == 0 {
        report.add(
            "NO_DATA",
            Severity::Error,
            None,
            None,
            "Aucune ligne comptable <ligne> dans le fichier XML.",
        );
        reliable = false;
    }
    checks.finish(report);
    if reliable {
        report.totals = Totals {
            debit: Some(debit.normalized().to_plain_string()),
            credit: Some(credit.normalized().to_plain_string()),
            balanced: Some(debit == credit),
        };
    }
}

fn field(doc: &Document<'_>, parent: NodeId, name: &str) -> String {
    children(doc, parent, name)
        .next()
        .map(|n| doc.text_content_deep(n).trim().to_owned())
        .unwrap_or_default()
}
