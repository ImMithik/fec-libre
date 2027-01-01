use super::*;
use crate::Status;
#[test]
fn aggregation_limits_never_publish_a_partial_balance() {
    let mut checks = Checks::new(&Options::default());
    checks.max_groups = 1;
    let one = BigDecimal::from(1);
    let zero = BigDecimal::zero();
    for number in ["1", "2"] {
        checks.push(Row {
            line: 2,
            journal: "AC",
            number,
            date: Some(20240101),
            validated: Some(20240101),
            chronology_scope: "",
            account: "401",
            auxiliary: "",
            lettering: "",
            lettering_date: None,
            debit: &one,
            credit: &zero,
        });
    }
    let mut report = Report::new("test", &Options::default());
    report.data_lines = 2;
    checks.finish(&mut report);
    let report = report.finish();
    assert_eq!(report.status, Status::Incomplete);
    assert!(report.counts_by_code.contains_key("ACCOUNTING_LIMIT"));
    assert!(!report.counts_by_code.contains_key("ENTRY_UNBALANCED"));
    assert_eq!(report.accounting.status, "unavailable");
}
#[test]
fn date_normalization_is_calendar_based_and_never_lexicographic_xml() {
    assert_eq!(day("2024-02-29T12:00:00Z", true), Some(20240229));
    assert_eq!(day("20240229", false), Some(20240229));
    assert_eq!(day("2023-02-29", true), None);
    assert_eq!(day("-2024-02-29", true), None);
}
