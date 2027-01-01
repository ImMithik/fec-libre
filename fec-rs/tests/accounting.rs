use fec_libre::{Options, Profile, Report, Severity, Status, analyze};
use std::io::Cursor;
const HEAD: &str = "JournalCode|JournalLib|EcritureNum|EcritureDate|CompteNum|CompteLib|CompAuxNum|CompAuxLib|PieceRef|PieceDate|EcritureLib|Debit|Credit|EcritureLet|DateLet|ValidDate|Montantdevise|Idevise";
fn row(journal: &str, number: &str, account: &str, d: &str, c: &str) -> Vec<String> {
    vec![
        journal, "Journal", number, "20240101", account, "Compte", "", "", "P1", "20240101",
        "Libellé", d, c, "", "", "20240101", "", "",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}
fn text(rows: &[Vec<String>]) -> String {
    format!(
        "{HEAD}\n{}\n",
        rows.iter()
            .map(|r| r.join("|"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}
fn run(rows: &[Vec<String>]) -> Report {
    analyze(
        Cursor::new(text(rows)),
        "123456789FEC20241231.txt",
        &Options::default(),
    )
}
fn has(r: &Report, code: &str) -> bool {
    r.counts_by_code.contains_key(code)
}
fn pair(journal: &str, number: &str) -> Vec<Vec<String>> {
    vec![
        row(journal, number, "411", "100,00", "0"),
        row(journal, number, "512", "0", "100,00"),
    ]
}
fn set(rows: &mut [Vec<String>], index: usize, value: &str) {
    for r in rows {
        r[index] = value.into();
    }
}
fn xml(rows: &[Vec<String>]) -> String {
    // Preserve first-seen journal and entry order while grouping non-adjacent lines.
    let mut journals: Vec<String> = vec![];
    for r in rows {
        if !journals.contains(&r[0]) {
            journals.push(r[0].clone());
        }
    }
    let date = |s: &str| format!("{}-{}-{}", &s[..4], &s[4..6], &s[6..]);
    let mut out = String::from("<comptabilite><exercice><DateCloture>2024-12-31</DateCloture>");
    for journal in journals {
        out.push_str(&format!(
            "<journal><JournalCode>{journal}</JournalCode><JournalLib>Journal</JournalLib>"
        ));
        let mut entries: Vec<String> = vec![];
        for r in rows.iter().filter(|r| r[0] == journal) {
            if !entries.contains(&r[2]) {
                entries.push(r[2].clone());
            }
        }
        for number in entries {
            let lines = rows
                .iter()
                .filter(|r| r[0] == journal && r[2] == number)
                .collect::<Vec<_>>();
            let r = lines[0];
            out.push_str(&format!("<ecriture><EcritureNum>{number}</EcritureNum><EcritureDate>{}</EcritureDate><EcritureLib>Libellé</EcritureLib><PieceRef>P1</PieceRef><PieceDate>2024-01-01</PieceDate>",date(&r[3])));
            if !r[13].is_empty() {
                out.push_str(&format!("<EcritureLet>{}</EcritureLet>", r[13]));
            }
            if !r[14].is_empty() {
                out.push_str(&format!("<DateLet>{}</DateLet>", date(&r[14])));
            }
            out.push_str(&format!("<ValidDate>{}</ValidDate>", date(&r[15])));
            for r in lines {
                out.push_str(&format!(
                    "<ligne><CompteNum>{}</CompteNum><CompteLib>Compte</CompteLib>",
                    r[4]
                ));
                if !r[6].is_empty() {
                    out.push_str(&format!("<CompteAuxNum>{}</CompteAuxNum>", r[6]));
                }
                if r[11] != "0" {
                    out.push_str(&format!("<Debit>{}</Debit>", r[11].replace(',', ".")));
                } else {
                    out.push_str(&format!("<Credit>{}</Credit>", r[12].replace(',', ".")));
                }
                out.push_str("</ligne>");
            }
            out.push_str("</ecriture>");
        }
        out.push_str("</journal>");
    }
    out.push_str("</exercice></comptabilite>");
    out
}
fn run_xml(rows: &[Vec<String>]) -> Report {
    analyze(
        Cursor::new(xml(rows)),
        "123456789FEC20241231.xml",
        &Options::default(),
    )
}
#[test]
fn exact_balanced_entries_in_text_and_xml() {
    let mut rows = vec![
        row("AC", "1", "411", "0,1", "0"),
        row("AC", "1", "411", "0,2", "0"),
        row("AC", "1", "512", "0", "0,3"),
    ];
    rows.extend(pair("BQ", "2"));
    for r in [run(&rows), run_xml(&rows)] {
        assert_eq!(r.errors, 0, "{:?}", r.diagnostics);
        assert_eq!(r.accounting.entries_checked, 2);
        assert_eq!(r.accounting.status, "completed");
    }
}
#[test]
fn global_balance_cannot_hide_unbalanced_entries_or_journals() {
    let rows = vec![
        row("AC", "1", "411", "100", "0"),
        row("AC", "1", "512", "0", "80"),
        row("BQ", "1", "411", "80", "0"),
        row("BQ", "1", "512", "0", "100"),
    ];
    for r in [run(&rows), run_xml(&rows)] {
        assert_eq!(r.totals.balanced, Some(true));
        assert_eq!(r.counts_by_code["ENTRY_UNBALANCED"], 2);
        assert_eq!(r.status, Status::ErrorsDetected);
    }
}
#[test]
fn interleaved_rows_and_multi_line_vat_entry_are_grouped() {
    let rows = vec![
        row("AC", "A", "401", "0", "120"),
        row("AC", "B", "411", "50", "0"),
        row("AC", "A", "607", "100", "0"),
        row("AC", "B", "512", "0", "50"),
        row("AC", "A", "445", "20", "0"),
    ];
    let r = run(&rows);
    assert_eq!(r.errors, 0, "{:?}", r.diagnostics);
    assert_eq!(r.accounting.entries_checked, 2);
}
#[test]
fn signed_and_montant_sens_amounts_keep_correct_direction() {
    let rows = vec![
        row("AC", "1", "401", "-100", "0"),
        row("AC", "1", "607", "0", "-100"),
    ];
    for r in [run(&rows), run_xml(&rows)] {
        assert!(!has(&r, "ENTRY_UNBALANCED"));
    }
    let txt = text(&pair("AC", "1"))
        .replace("Debit|Credit", "Montant|Sens")
        .replace("100,00|0", "100,00|D")
        .replace("0|100,00", "100,00|C");
    let r = analyze(
        Cursor::new(txt),
        "123456789FEC20241231.txt",
        &Options::default(),
    );
    assert_eq!(r.errors, 0);
    assert_eq!(r.accounting.entries_checked, 1);
}
#[test]
fn mismatched_dates_within_an_entry_are_reported_once() {
    let mut rows = pair("AC", "1");
    rows[1][3] = "20240102".into();
    rows[1][15] = "20240102".into();
    let r = run(&rows);
    assert_eq!(r.counts_by_code["ENTRY_DATE_MISMATCH"], 1);
    assert!(!has(&r, "ENTRY_UNBALANCED"));
}
#[test]
fn chronology_uses_validation_date_not_accounting_or_invoice_date() {
    let mut rows = pair("AC", "1");
    set(&mut rows, 15, "20240201");
    let mut later = pair("AC", "2");
    set(&mut later, 3, "20231231");
    set(&mut later, 15, "20240202");
    rows.extend(later);
    for r in [run(&rows), run_xml(&rows)] {
        assert!(!has(&r, "VALIDATION_ORDER"), "{:?}", r.diagnostics);
    }
    set(&mut rows[2..], 15, "20240131");
    for r in [run(&rows), run_xml(&rows)] {
        assert_eq!(r.counts_by_code["VALIDATION_ORDER"], 1);
        assert_eq!(
            r.diagnostics
                .iter()
                .find(|d| d.code == "VALIDATION_ORDER")
                .unwrap()
                .severity,
            Severity::Warning
        );
    }
}
#[test]
fn text_order_is_global_and_xml_order_is_within_each_journal() {
    let mut rows = pair("AC", "1");
    set(&mut rows, 15, "20240202");
    let mut other = pair("BQ", "1");
    set(&mut other, 15, "20240201");
    rows.extend(other);
    assert!(has(&run(&rows), "VALIDATION_ORDER"));
    assert!(!has(&run_xml(&rows), "VALIDATION_ORDER"));
}
#[test]
fn same_day_validation_is_not_a_sequence_number_check() {
    let mut rows = pair("AC", "99");
    rows.extend(pair("AC", "1"));
    for r in [run(&rows), run_xml(&rows)] {
        assert!(!has(&r, "VALIDATION_ORDER"));
        assert_eq!(r.errors, 0);
    }
}
#[test]
fn validation_before_entry_is_an_alert() {
    let mut rows = pair("AC", "1");
    set(&mut rows, 3, "20240201");
    for r in [run(&rows), run_xml(&rows)] {
        assert!(has(&r, "VALIDATION_BEFORE_ENTRY"));
    }
}
fn lettered_pair() -> Vec<Vec<String>> {
    let mut rows = pair("AC", "1");
    rows.extend(vec![
        row("BQ", "2", "512", "100,00", "0"),
        row("BQ", "2", "411", "0", "100,00"),
    ]);
    set(&mut rows, 13, "A");
    set(&mut rows, 14, "20240201");
    rows
}
#[test]
fn lettering_can_match_across_journals_and_multiple_lines() {
    let rows = lettered_pair();
    for r in [run(&rows), run_xml(&rows)] {
        assert!(!has(&r, "LETTERING_UNBALANCED"), "{:?}", r.diagnostics);
        assert_eq!(r.accounting.lettering_groups_checked, 2);
    }
}
#[test]
fn partial_lettering_is_a_warning_not_a_rejection() {
    let mut rows = lettered_pair();
    rows[2][11] = "60".into();
    rows[3][12] = "60".into();
    for r in [run(&rows), run_xml(&rows)] {
        assert_eq!(r.errors, 0);
        assert_eq!(r.counts_by_code["LETTERING_UNBALANCED"], 2);
        assert!(
            r.diagnostics
                .iter()
                .filter(|d| d.code == "LETTERING_UNBALANCED")
                .all(|d| d.severity == Severity::Warning)
        );
    }
}
#[test]
fn equal_lettering_codes_do_not_merge_accounts_or_auxiliaries_or_case() {
    let mut rows = lettered_pair();
    rows[0][6] = "CLIENT_A".into();
    rows[3][6] = "CLIENT_B".into();
    for r in [run(&rows), run_xml(&rows)] {
        assert_eq!(r.accounting.lettering_groups_checked, 3);
        assert_eq!(r.counts_by_code["LETTERING_UNBALANCED"], 2);
    }
    rows = lettered_pair();
    set(&mut rows[2..], 13, "a");
    assert_eq!(run(&rows).accounting.lettering_groups_checked, 4);
}
#[test]
fn lettering_fields_and_dates_are_checked_without_forcing_unused_lettering() {
    assert_eq!(run(&pair("AC", "1")).accounting.lettering_groups_checked, 0);
    let mut rows = lettered_pair();
    set(&mut rows, 14, "");
    assert!(has(&run(&rows), "LETTERING_PAIR"));
    set(&mut rows, 13, "");
    set(&mut rows, 14, "20240201");
    assert!(has(&run(&rows), "LETTERING_PAIR"));
    set(&mut rows, 13, "A");
    set(&mut rows, 14, "20231231");
    for r in [run(&rows), run_xml(&rows)] {
        assert!(has(&r, "LETTERING_BEFORE_ENTRY"));
    }
    set(&mut rows, 14, "20240201");
    set(&mut rows[2..], 14, "20240202");
    for r in [run(&rows), run_xml(&rows)] {
        assert!(has(&r, "LETTERING_DATE_MISMATCH"));
    }
}
#[test]
fn lettering_after_year_end_is_not_rejected() {
    let mut rows = lettered_pair();
    set(&mut rows, 14, "20250115");
    for r in [run(&rows), run_xml(&rows)] {
        assert_eq!(r.errors, 0);
        assert!(!has(&r, "LETTERING_BEFORE_ENTRY"));
    }
}
#[test]
fn bad_rows_and_invalid_amounts_never_create_false_imbalance_diagnostics() {
    for txt in [
        text(&pair("AC", "1")).replace("100,00|0", "bad|0"),
        text(&pair("AC", "1")) + "bad row\n",
        text(&pair("AC", "1")).replace("AC|Journal|1", "AC|Journal|"),
    ] {
        let r = analyze(
            Cursor::new(txt),
            "123456789FEC20241231.txt",
            &Options::default(),
        );
        assert_eq!(r.accounting.status, "unavailable");
        assert!(!has(&r, "ENTRY_UNBALANCED"));
        assert!(!has(&r, "LETTERING_UNBALANCED"));
    }
    let xml = xml(&pair("AC", "1")).replace("<Debit>100.00</Debit>", "<Debit>INF</Debit>");
    let r = analyze(
        Cursor::new(xml),
        "123456789FEC20241231.xml",
        &Options::default(),
    );
    assert_eq!(r.accounting.status, "unavailable");
    assert!(!has(&r, "ENTRY_UNBALANCED"));
}
#[test]
fn treasury_profile_without_validation_dates_reports_partial_coverage() {
    let mut rows = pair("AC", "1");
    set(&mut rows, 15, "");
    rows[0][11] = "120".into();
    for r in &mut rows {
        r.extend(["20240101", "Virement", "Achat"].map(str::to_owned));
    }
    let txt = text(&rows).replacen(HEAD, &format!("{HEAD}|DateRglt|ModeRglt|NatOp"), 1);
    let r = analyze(
        Cursor::new(txt),
        "123456789FEC20241231.txt",
        &Options {
            profile: Profile::BAT,
            ..Options::default()
        },
    );
    assert_eq!(r.errors, 0);
    assert_eq!(r.accounting.status, "partial");
    assert!(has(&r, "ENTRY_UNBALANCED"));
    assert_eq!(r.accounting.chronology_dates_checked, 0);
}
#[test]
fn diagnostic_limits_count_aggregate_findings_and_json_is_deterministic() {
    let rows = vec![
        row("AC", "1", "411", "100", "0"),
        row("AC", "2", "512", "0", "100"),
    ];
    let options = Options {
        max_diagnostics: 0,
        ..Options::default()
    };
    let a = analyze(
        Cursor::new(text(&rows)),
        "123456789FEC20241231.txt",
        &options,
    );
    assert_eq!(a.counts_by_code["ENTRY_UNBALANCED"], 2);
    assert_eq!(a.diagnostics_omitted, 2);
    assert!(a.diagnostics.is_empty());
    assert_eq!(
        serde_json::to_string(&run(&rows)).unwrap(),
        serde_json::to_string(&run(&rows)).unwrap()
    );
}
#[test]
fn interrupted_read_discards_pending_accounting_findings() {
    use std::io::{self, BufReader, Read};
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("Interrupted source"))
        }
    }
    let rows = vec![row("AC", "1", "411", "100", "0")];
    let reader = Cursor::new(text(&rows)).chain(Broken);
    let r = analyze(
        BufReader::new(reader),
        "123456789FEC20241231.txt",
        &Options::default(),
    );
    assert_eq!(r.status, Status::Incomplete);
    assert_eq!(r.accounting.status, "unavailable");
    assert!(!has(&r, "ENTRY_UNBALANCED"));
}
#[test]
fn malformed_xml_does_not_publish_accounting_totals() {
    let malformed = xml(&pair("AC", "1")).replace("</exercice>", "");
    let r = analyze(
        Cursor::new(malformed),
        "123456789FEC20241231.xml",
        &Options::default(),
    );
    assert_eq!(r.status, Status::Incomplete);
    assert_eq!(r.accounting.status, "not_run");
    assert!(!has(&r, "ENTRY_UNBALANCED"));
}
#[test]
fn xml_missing_entry_identifier_exposes_unavailable_checks() {
    let xml = xml(&pair("AC", "1")).replace("<EcritureNum>1</EcritureNum>", "<EcritureNum/>");
    let r = analyze(
        Cursor::new(xml),
        "123456789FEC20241231.xml",
        &Options::default(),
    );
    assert_eq!(r.accounting.status, "unavailable");
    assert!(has(&r, "VALUE_REQUIRED"));
    assert!(!has(&r, "ACCOUNTING_UNAVAILABLE"));
    assert!(!has(&r, "ENTRY_UNBALANCED"));
}
#[test]
fn balance_severity_is_explicit_for_all_four_profiles() {
    for (profile, extra) in [
        (Profile::BIC, 0),
        (Profile::COM, 0),
        (Profile::BAT, 3),
        (Profile::BNCT, 4),
    ] {
        let mut rows = pair("AC", "1");
        rows[0][11] = "120".into();
        let extra_names = ["DateRglt", "ModeRglt", "NatOp", "IdClient"];
        let extra_values = ["20240101", "Virement", "Achat", "Client"];
        for row in &mut rows {
            row.extend(extra_values[..extra].iter().map(|s| s.to_string()));
        }
        let heading = if extra == 0 {
            HEAD.to_owned()
        } else {
            format!("{HEAD}|{}", extra_names[..extra].join("|"))
        };
        let txt = text(&rows).replacen(HEAD, &heading, 1);
        let report = analyze(
            Cursor::new(txt),
            "123456789FEC20241231.txt",
            &Options {
                profile,
                ..Options::default()
            },
        );
        let error = report
            .diagnostics
            .iter()
            .find(|d| d.code == "ENTRY_UNBALANCED")
            .unwrap();
        assert_eq!(
            error.severity,
            if extra == 0 {
                Severity::Error
            } else {
                Severity::Warning
            }
        );
        assert_eq!(report.accounting.entries_checked, 1);
    }
}
