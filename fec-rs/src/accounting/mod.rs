// SPDX-License-Identifier: CECILL-2.1
//! Cross-row checks, shared by text and XML; never finalize from a partial input.
mod dates;
mod finish;
use crate::{Options, Report, Severity};
use bigdecimal::{BigDecimal, Zero};
pub use dates::day;
use std::collections::BTreeMap;
pub struct Row<'a> {
    pub line: u64,
    pub journal: &'a str,
    pub number: &'a str,
    pub date: Option<u32>,
    pub validated: Option<u32>,
    /// XML groups journals structurally; text uses one global ordering scope.
    pub chronology_scope: &'a str,
    pub account: &'a str,
    pub auxiliary: &'a str,
    pub lettering: &'a str,
    pub lettering_date: Option<u32>,
    pub debit: &'a BigDecimal,
    pub credit: &'a BigDecimal,
}
struct Group {
    first: u64,
    rows: u64,
    debit: BigDecimal,
    credit: BigDecimal,
    date: Option<u32>,
    validated: Option<u32>,
    inconsistent: bool,
}
impl Group {
    fn new(line: u64, date: Option<u32>, validated: Option<u32>) -> Self {
        Self {
            first: line,
            rows: 0,
            debit: BigDecimal::zero(),
            credit: BigDecimal::zero(),
            date,
            validated,
            inconsistent: false,
        }
    }
    fn add(&mut self, row: &Row<'_>) {
        self.rows += 1;
        self.debit += row.debit;
        self.credit += row.credit;
    }
}
pub struct Checks {
    entries: BTreeMap<(String, String), Group>,
    lettering: BTreeMap<(String, String, String), Group>,
    previous: BTreeMap<String, (u32, u64)>,
    pending: Report,
    valid: bool,
    limit_hit: bool,
    max_groups: usize,
    key_bytes: usize,
    date_count: u64,
    undated: u64,
}
impl Checks {
    pub fn new(options: &Options) -> Self {
        Self {
            entries: BTreeMap::new(),
            lettering: BTreeMap::new(),
            previous: BTreeMap::new(),
            pending: Report::new("", options),
            valid: true,
            limit_hit: false,
            max_groups: 100_000,
            key_bytes: 0,
            date_count: 0,
            undated: 0,
        }
    }
    pub fn invalidate(&mut self) {
        self.valid = false;
    }
    fn reserve(&mut self, bytes: usize) -> bool {
        if self.entries.len() + self.lettering.len() >= self.max_groups
            || bytes > 4096
            || self.key_bytes.saturating_add(bytes) > 32 * 1024 * 1024
        {
            self.limit_hit = true;
            self.valid = false;
            return false;
        }
        self.key_bytes += bytes;
        true
    }
    pub fn push(&mut self, row: Row<'_>) {
        if !self.valid {
            return;
        }
        if row.number.is_empty() || (!row.lettering.is_empty() && row.account.is_empty()) {
            self.invalidate();
            return;
        }
        let key = (row.journal.to_owned(), row.number.to_owned());
        if !self.entries.contains_key(&key) {
            if !self.reserve(key.0.len() + key.1.len()) {
                return;
            }
            self.entries
                .insert(key.clone(), Group::new(row.line, row.date, row.validated));
        }
        let entry = self.entries.get_mut(&key).unwrap();
        if !entry.inconsistent && (entry.date != row.date || entry.validated != row.validated) {
            entry.inconsistent = true;
            self.pending.add("ENTRY_DATE_MISMATCH", Severity::Error, Some(row.line), Some("EcritureNum"), format!("Les dates diffèrent dans une même écriture (première ligne {}). Vérifiez son numéro, sa date comptable et sa date de validation.",entry.first));
        }
        entry.add(&row);
        if let Some(date) = row.validated {
            self.date_count += 1;
            if let Some(&(previous, line)) = self.previous.get(row.chronology_scope)
                && date < previous
            {
                self.pending.add("VALIDATION_ORDER", Severity::Warning, Some(row.line), Some("ValidDate"), format!("La date de validation précède celle de la ligne {line}. Vérifiez l’ordre des écritures dans l’export."));
            }
            self.previous
                .insert(row.chronology_scope.to_owned(), (date, row.line));
        } else {
            self.undated += 1;
        }
        if row
            .date
            .zip(row.validated)
            .is_some_and(|(date, validated)| validated < date)
        {
            self.pending.add("VALIDATION_BEFORE_ENTRY", Severity::Warning, Some(row.line), Some("ValidDate"), "La validation est antérieure à la date comptable de l’écriture. Vérifiez ces dates.");
        }
        if row.lettering.is_empty() != row.lettering_date.is_none() {
            self.pending.add("LETTERING_PAIR", Severity::Warning, Some(row.line), Some("EcritureLet"), "Le code de lettrage et sa date ne sont pas renseignés ensemble. Vérifiez les informations exportées.");
        }
        if row.lettering.is_empty() {
            return;
        }
        if row
            .date
            .zip(row.lettering_date)
            .is_some_and(|(date, lettered)| lettered < date)
        {
            self.pending.add(
                "LETTERING_BEFORE_ENTRY",
                Severity::Warning,
                Some(row.line),
                Some("DateLet"),
                "La date de lettrage précède la date comptable de cette ligne.",
            );
        }
        let key = (
            row.account.to_owned(),
            row.auxiliary.to_owned(),
            row.lettering.to_owned(),
        );
        if !self.lettering.contains_key(&key) {
            if !self.reserve(key.0.len() + key.1.len() + key.2.len()) {
                return;
            }
            self.lettering
                .insert(key.clone(), Group::new(row.line, row.lettering_date, None));
        }
        let group = self.lettering.get_mut(&key).unwrap();
        if !group.inconsistent && group.date != row.lettering_date {
            group.inconsistent = true;
            self.pending.add("LETTERING_DATE_MISMATCH", Severity::Warning, Some(row.line), Some("DateLet"), format!("Plusieurs dates sont associées au même lettrage dans ce compte et cet auxiliaire (première ligne {}).",group.first));
        }
        group.add(&row);
    }
}
#[cfg(test)]
mod tests;
