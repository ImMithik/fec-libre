// SPDX-License-Identifier: CECILL-2.1
use crate::{Report, Severity};
use uppsala::ValidationError;
/// XSD positions use byte columns. Build the line index once, including for minified XML.
pub fn append(text: &str, errors: Vec<ValidationError>, schema: &str, report: &mut Report) {
    let mut starts = vec![0];
    starts.extend(
        text.bytes()
            .enumerate()
            .filter_map(|(i, b)| (b == b'\n').then_some(i + 1)),
    );
    for error in errors {
        let field = error.line.zip(error.column).and_then(|(line, column)| {
            let start = starts
                .get(line.checked_sub(1)?)?
                .checked_add(column.checked_sub(1)?)?;
            let tag = text.get(start..)?.strip_prefix('<')?;
            let name = tag
                .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
                .next()?;
            (!name.is_empty() && !name.starts_with(['!', '?'])).then_some(name)
        });
        let detail = if error
            .message
            .contains("does not match any union member type")
            && field.is_some_and(|s| s.contains("Date"))
        {
            "Date XML invalide : utilisez AAAA-MM-JJ ou AAAA-MM-JJThh:mm:ss, avec une date et une heure réelles.".into()
        } else {
            format!("Non conforme à {schema} : {}", error.message)
        };
        let message = if let Some(column) = error.column {
            format!("{detail} (colonne XML {column})")
        } else {
            detail
        };
        report.add(
            "XML_SCHEMA",
            Severity::Error,
            error.line.map(|n| n as u64),
            field,
            message,
        );
    }
}
