use fec_libre::{Options, Profile, Report, Status, analyze};
use std::io::Cursor;
const CASES: [(Profile, &str); 4] = [
    (
        Profile::BIC,
        include_str!("fixtures/xml_formatA47A-I-VII-1_valide.xml"),
    ),
    (
        Profile::COM,
        include_str!("fixtures/xml_formatA47A-I-VIII-3_valide.xml"),
    ),
    (
        Profile::BAT,
        include_str!("fixtures/xml_formatA47A-I-VIII-5_valide.xml"),
    ),
    (
        Profile::BNCT,
        include_str!("fixtures/xml_formatA47A-I-VIII-7_valide.xml"),
    ),
];
fn run(xml: &str, profile: Profile) -> Report {
    analyze(
        Cursor::new(xml),
        "123456789FEC20241231.xml",
        &Options {
            profile,
            ..Options::default()
        },
    )
}
fn replace(xml: &str, tag: &str, content: &str) -> String {
    let start = xml.find(&format!("<{tag}>")).unwrap();
    let end = xml[start..].find(&format!("</{tag}>")).unwrap() + start + tag.len() + 3;
    format!("{}<{tag}>{content}</{tag}>{}", &xml[..start], &xml[end..])
}
#[test]
fn mandatory_strings_reject_all_empty_forms_in_all_profiles() {
    for (profile, base) in CASES {
        for field in ["EcritureNum", "EcritureLib", "PieceRef", "CompteLib"] {
            for empty in ["", " \t\n ", "&#32;&#9;&#10;", "<![CDATA[   ]]>", "\u{a0}"] {
                let r = run(&replace(base, field, empty), profile);
                assert_eq!(
                    r.errors, 1,
                    "{profile:?}/{field}/{empty:?}: {:?}",
                    r.diagnostics
                );
                assert_eq!(r.counts_by_code.get("VALUE_REQUIRED"), Some(&1));
                assert!(!r.counts_by_code.contains_key("XML_SCHEMA"));
                assert_eq!(r.accounting.status, "unavailable");
                assert_eq!(r.totals.balanced, Some(true));
                assert_eq!(r.diagnostics[0].field.as_deref(), Some(field));
            }
            let xml = replace(base, field, "")
                .replace(&format!("<{field}></{field}>"), &format!("<{field}/>"));
            assert_eq!(run(&xml, profile).errors, 1);
        }
    }
}
#[test]
fn journal_requiredness_depends_on_profile() {
    for (profile, base) in CASES {
        for field in ["JournalCode", "JournalLib"] {
            let r = run(&replace(base, field, " "), profile);
            let commercial = matches!(profile, Profile::BIC | Profile::COM);
            assert_eq!(
                r.errors,
                u64::from(commercial),
                "{profile:?}/{field}: {:?}",
                r.diagnostics
            );
        }
    }
}
#[test]
fn valid_unicode_entities_and_optional_empty_strings_are_preserved() {
    for (profile, base) in CASES {
        let xml = replace(base, "PieceRef", "<![CDATA[Référence été]]>&amp;&#49;").replace(
            "</CompteLib>",
            "</CompteLib><CompAuxNum/><CompAuxLib/><Montantdevise/><Idevise/>",
        );
        let r = run(&xml, profile);
        assert_eq!(r.exit_code(), 0, "{:?}", r.diagnostics);
        assert_eq!(r.accounting.status, "completed");
    }
}
#[test]
fn missing_or_invalid_typed_fields_stay_schema_errors_without_duplicates() {
    for (profile, base) in CASES {
        for tag in ["CompteNum", "EcritureDate", "PieceDate"] {
            let r = run(&replace(base, tag, ""), profile);
            assert!(r.counts_by_code.contains_key("XML_SCHEMA"));
            assert!(!r.counts_by_code.contains_key("VALUE_REQUIRED"));
            assert!(r.totals.debit.is_none());
        }
    }
}
#[test]
fn inherited_values_are_reported_once_and_physical_lines_are_accurate() {
    let xml = CASES[0].1.replace("><", ">\n<");
    let xml = replace(&xml, "JournalLib", "");
    let xml = replace(&xml, "PieceRef", "");
    let r = run(&xml, Profile::BIC);
    assert_eq!(r.counts_by_code["VALUE_REQUIRED"], 2);
    for d in &r.diagnostics {
        if d.code == "VALUE_REQUIRED" {
            let line = xml.lines().nth(d.line.unwrap() as usize - 1).unwrap();
            assert!(line.contains(d.field.as_deref().unwrap()), "{d:?}: {line}");
        }
    }
}
#[test]
fn extension_fields_do_not_trigger_content_checks() {
    let xml = CASES[0].1.replace("</ligne>", "<extension><JournalLib/><PieceRef/><CompteLib/><Montantdevise>ABC</Montantdevise><Debit>0</Debit></extension></ligne>");
    let r = run(&xml, Profile::BIC);
    assert_eq!(r.errors, 0);
    assert_eq!(r.warnings, 0);
    assert_eq!(r.totals.debit.as_deref(), Some("100"));
}
#[test]
fn currency_string_must_be_numeric_and_finite_but_can_be_empty() {
    for (profile, base) in CASES {
        for value in [
            "ABC", "INF", "-INF", "NaN", "1 000", "1,2.3", "1e", "1e+", "1e2e3", "erreur", "1e1.5",
            "1_000", "--1",
        ] {
            let xml = base.replace(
                "</CompteLib>",
                &format!("</CompteLib><Montantdevise>{value}</Montantdevise>"),
            );
            let r = run(&xml, profile);
            assert_eq!(
                r.counts_by_code.get("AMOUNT_INVALID"),
                Some(&2),
                "{value}: {:?}",
                r.diagnostics
            );
            assert!(!r.counts_by_code.contains_key("XML_SCHEMA"));
            assert_eq!(r.totals.balanced, Some(true));
        }
        for value in ["", "  ", "-12.34", "12,34", "+1.25e2", "0", ".5", "1."] {
            let xml = base.replace(
                "</CompteLib>",
                &format!("</CompteLib><Montantdevise>{value}</Montantdevise>"),
            );
            assert_eq!(run(&xml, profile).exit_code(), 0, "{value}");
        }
    }
}
#[test]
fn currency_limits_mark_analysis_incomplete() {
    for value in [
        "1e1001".to_owned(),
        "1e9999999999".to_owned(),
        "9".repeat(129),
    ] {
        let xml = CASES[0].1.replace(
            "</CompteLib>",
            &format!("</CompteLib><Montantdevise>{value}</Montantdevise>"),
        );
        let r = run(&xml, Profile::BIC);
        assert_eq!(r.status, Status::Incomplete);
        assert!(r.counts_by_code.contains_key("AMOUNT_LIMIT"));
        assert!(r.totals.debit.is_none());
    }
}
#[test]
fn zero_debit_credit_and_montant_sens_raise_warnings() {
    for (profile, base) in CASES {
        let xml = base.replace("100.00", "0");
        for xml in [
            xml.clone(),
            xml.replace("<Debit>0</Debit>", "<Montant>-0e2</Montant><Sens>D</Sens>"),
        ] {
            let r = run(&xml, profile);
            assert_eq!(r.counts_by_code["DEBIT_CREDIT"], 2);
            assert_eq!(r.exit_code(), 0);
            assert_eq!(r.totals.balanced, Some(true));
        }
    }
}
#[test]
fn bounded_diagnostics_keep_exact_content_error_counts() {
    let xml = replace(CASES[0].1, "PieceRef", "")
        .replace("<CompteLib>Achats</CompteLib>", "<CompteLib/>");
    let r = analyze(
        Cursor::new(xml),
        "123456789FEC20241231.xml",
        &Options {
            max_diagnostics: 1,
            ..Options::default()
        },
    );
    assert_eq!(r.errors, 2);
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.counts_by_code["VALUE_REQUIRED"], 2);
}

#[test]
fn non_finite_base_amounts_are_errors_on_every_line() {
    for (profile, base) in CASES {
        for value in ["INF", "-INF", "NaN"] {
            let r = run(&base.replace("100.00", value), profile);
            assert_eq!(r.errors, 2);
            assert_eq!(r.counts_by_code["XML_NON_FINITE"], 2);
            assert_eq!(r.exit_code(), 1);
            assert!(r.totals.debit.is_none());
            assert!(!r.counts_by_code.contains_key("ACCOUNTING_UNAVAILABLE"));
        }
    }
}
