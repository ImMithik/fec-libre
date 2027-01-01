use fec_libre::{Options, Profile, Report, Status, analyze};
use std::io::{BufReader, Cursor, Read};
const BASE: &str = include_str!("fixtures/xml_formatA47A-I-VII-1_valide.xml");
const NAME: &str = "123456789FEC20241231.xml";
fn run(xml: impl AsRef<[u8]>) -> Report {
    analyze(Cursor::new(xml.as_ref()), NAME, &Options::default())
}
fn has(r: &Report, code: &str) -> bool {
    r.counts_by_code.contains_key(code)
}
#[test]
fn structure_order_occurrences_namespaces_and_attributes() {
    for xml in [
        BASE.replace("<JournalCode>AC</JournalCode>", ""),
        BASE.replace(
            "<JournalCode>AC</JournalCode><JournalLib>Achats</JournalLib>",
            "<JournalLib>Achats</JournalLib><JournalCode>AC</JournalCode>",
        ),
        BASE.replace(
            "<EcritureNum>1</EcritureNum>",
            "<EcritureNum>1</EcritureNum><EcritureNum>2</EcritureNum>",
        ),
        BASE.replace("<CompteNum>401</CompteNum>", "<CompteNum>AB1</CompteNum>"),
        BASE.replace("<journal>", "<journal surprise=\"oui\">"),
        BASE.replace(
            "<CompteLib>Fournisseurs</CompteLib>",
            "<CompteLib><nested/></CompteLib>",
        ),
        BASE.replace("<ValidDate>2024-12-31</ValidDate>", "<ValidDate/>"),
    ] {
        let r = run(&xml);
        assert!(has(&r, "XML_SCHEMA"), "{xml}: {:?}", r.diagnostics);
        assert!(r.totals.debit.is_none());
    }
    let r = run(BASE.replace("<comptabilite ", "<comptabilite xmlns=\"urn:foreign\" "));
    assert!(has(&r, "XML_ROOT"));
    assert!(has(&run("<journal/>"), "XML_ROOT"));
}
#[test]
fn dates_timezone_datetime_and_invalid_calendar() {
    for value in [
        "2024-02-29",
        "2024-12-31Z",
        "2024-12-31T23:59:59+01:00",
        "2024-12-31T12:30:01.123",
    ] {
        assert_eq!(
            run(BASE.replace("2024-12-31", value)).exit_code(),
            0,
            "{value}"
        );
    }
    for value in [
        "2024-02-30",
        "2023-02-29",
        "20241231",
        "2024-13-01",
        "2024-12-31T25:00:00",
    ] {
        assert!(
            has(&run(BASE.replace("2024-12-31", value)), "XML_SCHEMA"),
            "{value}"
        );
    }
}
#[test]
fn montant_sens_scientific_notation_and_exact_totals() {
    let xml = BASE
        .replace(
            "<Debit>100.00</Debit>",
            "<Montant>1.001e2</Montant><Sens>+1</Sens>",
        )
        .replace(
            "<Credit>100.00</Credit>",
            "<Montant>100.1</Montant><Sens>c</Sens>",
        );
    let r = run(&xml);
    assert_eq!(r.exit_code(), 0, "{:?}", r.diagnostics);
    assert_eq!(r.totals.debit.as_deref(), Some("100.1"));
    assert_eq!(r.totals.balanced, Some(true));
    assert!(has(
        &run(xml.replace("<Sens>c</Sens>", "<Sens>X</Sens>")),
        "XML_SCHEMA"
    ));
    assert!(has(&run(BASE.replace("100.00", "100,00")), "XML_SCHEMA"));
    let r = run(BASE.replace("100.00", "INF"));
    assert!(has(&r, "XML_NON_FINITE"));
    assert!(r.totals.debit.is_none());
    assert_eq!(
        run(BASE.replace("100.00", "1e100000")).status,
        Status::Incomplete
    );
}
#[test]
fn auxiliary_aliases_and_lax_extensions() {
    for alias in ["CompAuxNum", "CompteAuxNum"] {
        let r = run(BASE.replace(
            "<CompteLib>Achats</CompteLib>",
            &format!("<CompteLib>Achats</CompteLib><{alias}>F01</{alias}>"),
        ));
        assert_eq!(r.exit_code(), 0, "{:?}", r.diagnostics);
    }
    let r = run(BASE.replace(
        "</ligne>",
        "<extension><ligne><CompteNum>999</CompteNum><CompteLib>Extension</CompteLib><Debit>999</Debit></ligne></extension></ligne>",
    ));
    assert_eq!(r.exit_code(), 0, "{:?}", r.diagnostics);
    assert_eq!(r.data_lines, 2);
    assert_eq!(r.totals.debit.as_deref(), Some("100"));
}
#[test]
fn malformed_xml_dtd_entities_and_depth_fail_closed() {
    for xml in [
        BASE.replace("</ligne>", "</other>"),
        format!("{BASE}<second/>"),
        BASE.replace("Achat fictif", "Achat &undefined;"),
        BASE.replace(
            "<comptabilite ",
            "<!DOCTYPE comptabilite SYSTEM 'file:///etc/passwd'><comptabilite ",
        ),
        BASE.replace(
            "<comptabilite ",
            "<!DOCTYPE comptabilite [<!ENTITY x 'expanded'>]><comptabilite ",
        ),
        BASE.replace("Achat fictif", "Achat\u{0}fictif"),
        format!("{}{}", "<a>".repeat(65), "</a>".repeat(65)),
    ] {
        let r = run(&xml);
        assert_eq!(r.status, Status::Incomplete, "{:?}", r.diagnostics);
        assert!(r.totals.debit.is_none());
    }
    assert_eq!(
        run(BASE.replace("Achat fictif", "Achat &amp; frais &#233;")).exit_code(),
        0
    );
}
#[test]
fn xml_encodings_are_automatic_and_strict() {
    let utf8 = BASE.replace("Achat fictif", "Été");
    assert_eq!(run(format!("\u{feff}{utf8}")).exit_code(), 0);
    for (name, enc) in [
        ("windows-1252", encoding_rs::WINDOWS_1252),
        ("ISO-8859-15", encoding_rs::ISO_8859_15),
    ] {
        let text = utf8.replace("UTF-8", name);
        let (bytes, _, errors) = enc.encode(&text);
        assert!(!errors);
        let r = run(bytes);
        assert_eq!(r.exit_code(), 0, "{:?}", r.diagnostics);
        assert_eq!(r.xml_encoding.as_deref(), Some(name));
    }
    let latin = utf8
        .replace("UTF-8", "ISO-8859-1")
        .chars()
        .map(|c| c as u8)
        .collect::<Vec<_>>();
    assert_eq!(run(latin).exit_code(), 0);
    for le in [true, false] {
        let mut bytes = if le {
            vec![0xff, 0xfe]
        } else {
            vec![0xfe, 0xff]
        };
        for c in utf8.replace("UTF-8", "UTF-16").encode_utf16() {
            bytes.extend(if le { c.to_le_bytes() } else { c.to_be_bytes() });
        }
        assert_eq!(run(bytes).exit_code(), 0);
    }
    assert!(has(&run(BASE.replace("UTF-8", "unknown")), "XML_ENCODING"));
    assert!(has(
        &run(format!("\u{feff}{}", BASE.replace("UTF-8", "ISO-8859-1"))),
        "XML_ENCODING"
    ));
    let mut broken = BASE.as_bytes().to_vec();
    broken[100] = 0xff;
    assert!(has(&run(broken), "XML_ENCODING"));
}
#[test]
fn profile_selects_embedded_schema_and_remote_hint_is_not_loaded() {
    let xml = BASE.replace(
        "formatA47A-I-VII-1.xsd",
        "https://127.0.0.1:1/not-loaded.xsd",
    );
    let r = run(&xml);
    assert!(has(&r, "XML_SCHEMA_HINT"));
    assert!(r.analysis_complete);
    assert_eq!(r.errors, 0);
    let r = analyze(
        Cursor::new(BASE),
        NAME,
        &Options {
            profile: Profile::BNCT,
            ..Options::default()
        },
    );
    assert!(has(&r, "XML_SCHEMA"));
    assert!(has(&r, "XML_SCHEMA_HINT"));
}
#[test]
fn markup_detection_preserves_text_and_supports_tiny_reads() {
    let r = analyze(
        BufReader::with_capacity(1, Cursor::new(BASE)),
        "123456789FEC20241231.txt",
        &Options::default(),
    );
    assert_eq!(r.format, "xml");
    assert_eq!(r.exit_code(), 0);
    assert!(has(&run("not xml"), "XML_PARSE"));
}
#[test]
fn diagnostics_have_physical_xml_lines_and_are_bounded() {
    let xml = BASE
        .replace("><", ">\n<")
        .replace("2024-12-31", "2024-02-30");
    let r = analyze(
        Cursor::new(&xml),
        NAME,
        &Options {
            max_diagnostics: 1,
            ..Options::default()
        },
    );
    assert!(r.errors >= 4);
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.diagnostics_omitted, r.errors - 1);
    assert!(r.diagnostics[0].line.unwrap() > 1);
}
#[test]
fn size_and_io_errors_never_report_success() {
    let r = analyze(
        BufReader::new(std::io::repeat(b' ').take(64 * 1024 * 1024 + 1)),
        NAME,
        &Options::default(),
    );
    assert!(has(&r, "XML_SIZE_LIMIT"));
    assert_eq!(r.status, Status::Incomplete);
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("test read error"))
        }
    }
    assert_eq!(
        analyze(BufReader::new(Broken), NAME, &Options::default()).status,
        Status::Incomplete
    );
}
#[test]
fn empty_accounting_file_and_invalid_filename_are_not_clean() {
    let r = run(
        "<comptabilite><exercice><DateCloture>2024-12-31</DateCloture><journal><JournalCode>AC</JournalCode><JournalLib>Achats</JournalLib></journal></exercice></comptabilite>",
    );
    assert!(has(&r, "NO_DATA"));
    assert!(r.totals.debit.is_none());
    assert!(has(
        &analyze(Cursor::new(BASE), "wrong.xml", &Options::default()),
        "FILENAME"
    ));
}

#[test]
fn line_endings_preserve_diagnostic_locations_and_fields() {
    let xml = BASE
        .replace("><", ">\n<")
        .replace("<EcritureDate>2024-12-31", "<EcritureDate>2024-02-30");
    let line = xml
        .lines()
        .position(|s| s.starts_with("<EcritureDate>"))
        .unwrap() as u64
        + 1;
    for separator in ["\n", "\r\n", "\r"] {
        let report = run(xml.replace('\n', separator));
        let error = report
            .diagnostics
            .iter()
            .find(|d| d.field.as_deref() == Some("EcritureDate"))
            .unwrap();
        assert_eq!(error.line, Some(line));
        assert!(error.message.contains("Date XML invalide"));
    }
}
