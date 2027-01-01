// SPDX-License-Identifier: CECILL-2.1
//! Value checks after XSD validation. Traverse only declared accounting fields.
use super::children;
use crate::{Profile, Report, Severity, profiles};
use bigdecimal::BigDecimal;
use std::str::FromStr;
use uppsala::{Document, NodeId};

pub(super) fn required(
    doc: &Document<'_>,
    parent: NodeId,
    fields: &[&str],
    profile: Profile,
    line_of: &impl Fn(NodeId) -> u64,
    report: &mut Report,
) -> bool {
    let mut valid = true;
    for &field in fields {
        if !profiles::required(profile, field) {
            continue;
        }
        let node = children(doc, parent, field).next();
        if node.is_none_or(|n| doc.text_content_deep(n).trim().is_empty()) {
            report.add(
                "VALUE_REQUIRED",
                Severity::Error,
                Some(line_of(node.unwrap_or(parent))),
                Some(field),
                "Ce champ doit contenir une valeur ; une balise vide ou composée d’espaces ne suffit pas.",
            );
            valid = false;
        }
    }
    valid
}

/// Montantdevise is xs:string in the historical schemas, not a numeric type.
/// Empty is optional; a nonempty value must be a finite decimal number (historical comma tolerance included).
pub(super) fn currency(
    doc: &Document<'_>,
    line: NodeId,
    line_of: &impl Fn(NodeId) -> u64,
    report: &mut Report,
) {
    let Some(node) = children(doc, line, "Montantdevise").next() else {
        return;
    };
    let text = doc.text_content_deep(node);
    let value = text.trim();
    if value.is_empty() {
        return;
    }
    let exponent = value.split_once(['e', 'E']).map(|(_, e)| e);
    let bad_syntax = !value
        .bytes()
        .all(|b| b.is_ascii_digit() || b"+-.,eE".contains(&b))
        || exponent.is_some_and(|e| {
            let digits = e.strip_prefix(['+', '-']).unwrap_or(e);
            digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit())
        });
    let excessive_exponent = !bad_syntax
        && exponent.is_some_and(|e| e.parse::<i32>().map_or(true, |n| n.unsigned_abs() > 1000));
    if value.len() > 128 || excessive_exponent {
        report.incomplete(
            "AMOUNT_LIMIT",
            Some(line_of(node)),
            "Montant en devise trop long ou exposant supérieur à 1 000.",
        );
    } else if bad_syntax || BigDecimal::from_str(&value.replace(',', ".")).is_err() {
        report.add("AMOUNT_INVALID", Severity::Error, Some(line_of(node)), Some("Montantdevise"),
            "Montant en devise invalide : nombre fini attendu, avec point ou virgule décimale (notation scientifique autorisée en XML).");
    }
}
