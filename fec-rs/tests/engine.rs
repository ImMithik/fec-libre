use fec_libre::{Encoding, Options, Profile, Report, Status, analyze, analyze_path};
use std::{
    io::{self, BufReader, Cursor, Read},
    path::Path,
};
const NAME: &str = "123456789FEC20241231.txt";
const BASE: &str = include_str!("fixtures/txt_reference/123456789FEC20241231.txt");
fn run(text: &str) -> Report {
    analyze(Cursor::new(text), NAME, &Options::default())
}
fn has(r: &Report, code: &str) -> bool {
    r.counts_by_code.contains_key(code)
}
fn replace_field(text: &str, field: &str, value: &str) -> String {
    let mut rows: Vec<Vec<_>> = text
        .lines()
        .map(|l| l.split('|').map(str::to_owned).collect())
        .collect();
    let col = rows[0].iter().position(|v| v == field).unwrap();
    rows[1][col] = value.into();
    rows.into_iter()
        .map(|r| r.join("|"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}
#[test]
fn audit_corpus_40_cases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/expectations.json")).unwrap();
    assert_eq!(cases.len(), 40);
    for case in cases {
        let options = Options {
            profile: case["profile"].as_str().unwrap().parse().unwrap(),
            ..Options::default()
        };
        let path = root.join(case["file"].as_str().unwrap());
        let r = if path.extension().is_some_and(|x| x == "xml") {
            analyze(
                Cursor::new(std::fs::read(path).unwrap()),
                "123456789FEC20241231.xml",
                &options,
            )
        } else {
            analyze_path(path, &options)
        };
        assert_eq!(
            r.exit_code() as u64,
            case["exit_code"].as_u64().unwrap(),
            "{}: {:?}",
            case["id"],
            r.diagnostics
        );
        if let Some(code) = case["diagnostic"].as_str() {
            assert!(has(&r, code), "{} : {:?}", case["id"], r.diagnostics);
        }
        if case["id"] == "txt_reference" {
            assert_eq!(r.data_lines, 2);
            assert_eq!(r.totals.debit.as_deref(), Some("100"));
            assert_eq!(r.totals.balanced, Some(true));
        }
    }
}
#[test]
fn all_profile_columns_are_required_even_when_values_are_optional() {
    for (profile, fixture) in [
        (Profile::BIC, "txt_reference"),
        (Profile::COM, "txt_reference_com"),
        (Profile::BAT, "txt_reference_bat"),
        (Profile::BNCT, "txt_reference_bnct"),
    ] {
        let text = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(fixture)
                .join(NAME),
        )
        .unwrap();
        let rows: Vec<Vec<_>> = text.lines().map(|l| l.split('|').collect()).collect();
        for col in 0..rows[0].len() {
            let modified = rows
                .iter()
                .map(|r| {
                    r.iter()
                        .enumerate()
                        .filter(|(i, _)| *i != col)
                        .map(|(_, v)| *v)
                        .collect::<Vec<_>>()
                        .join("|")
                })
                .collect::<Vec<_>>()
                .join("\n");
            let r = analyze(
                Cursor::new(modified),
                NAME,
                &Options {
                    profile,
                    ..Options::default()
                },
            );
            assert!(has(&r, "COLUMN_MISSING"), "{profile:?} {}", rows[0][col]);
        }
    }
}
#[test]
fn required_values_and_optional_empty_cells() {
    for f in [
        "JournalCode",
        "JournalLib",
        "EcritureNum",
        "EcritureDate",
        "CompteNum",
        "CompteLib",
        "PieceRef",
        "PieceDate",
        "EcritureLib",
        "ValidDate",
    ] {
        let r = run(&replace_field(BASE, f, " "));
        assert!(has(&r, "VALUE_REQUIRED"), "{f}");
    }
    for f in [
        "CompAuxNum",
        "CompAuxLib",
        "EcritureLet",
        "DateLet",
        "Montantdevise",
        "Idevise",
    ] {
        assert_eq!(run(&replace_field(BASE, f, "")).errors, 0, "{f}");
    }
}
#[test]
fn leap_years_and_real_calendar_dates() {
    for v in ["20240229", "20000229", "20241231", "21000101"] {
        assert!(
            !has(
                &run(&replace_field(BASE, "EcritureDate", v)),
                "DATE_INVALID"
            ),
            "{v}"
        );
    }
    for v in [
        "19000229",
        "20230229",
        "20240431",
        "20240001",
        "20240100",
        "00000101",
        "2024-12-31",
        "20241231T12:00:00",
        "2024//12//31",
        "00000000",
        "２０２４１２３１",
    ] {
        assert!(
            has(
                &run(&replace_field(BASE, "EcritureDate", v)),
                "DATE_INVALID"
            ),
            "{v}"
        );
    }
}
#[test]
fn exact_totals_without_float_rounding() {
    let text = replace_field(BASE, "Debit", "0,1000000000000000000000000000001");
    let mut rows: Vec<_> = text.lines().map(str::to_owned).collect();
    let second_debit = replace_field(BASE, "Debit", "0,2")
        .lines()
        .nth(1)
        .unwrap()
        .to_owned();
    rows.push(second_debit);
    let r = run(&rows.join("\n"));
    assert_eq!(
        r.totals.debit.as_deref(),
        Some("0.3000000000000000000000000000001")
    );
    assert_eq!(r.totals.credit.as_deref(), Some("100"));
    assert_eq!(r.totals.balanced, Some(false));
    assert!(!has(&r, "BALANCE"));
}
#[test]
fn decimal_syntax_and_signs() {
    for value in ["-12,34", "+12,34", "0", "12", "00012,34", ""] {
        assert!(
            !has(&run(&replace_field(BASE, "Debit", value)), "AMOUNT_INVALID"),
            "{value}"
        );
    }
    for value in [
        "++1",
        "--1",
        "1-",
        "1E3",
        ",",
        "1,",
        "NaN",
        "1 234,56",
        "1\u{a0}234,56",
        "1.23",
        "1,2,3",
    ] {
        let r = run(&replace_field(BASE, "Debit", value));
        assert!(has(&r, "AMOUNT_INVALID"), "{value}");
        assert!(r.totals.debit.is_none());
    }
}
#[test]
fn amount_limits_are_incomplete_not_a_clean_report() {
    let r = run(&replace_field(BASE, "Debit", &"9".repeat(129)));
    assert_eq!(r.status, Status::Incomplete);
    assert!(has(&r, "AMOUNT_LIMIT"));
    assert!(r.totals.debit.is_none());
}
#[test]
fn montant_sens_and_invalid_or_mixed_columns() {
    let text = BASE
        .replace("Debit|Credit", "Montant|Sens")
        .replace("100,00|0", "100,00|D")
        .replace("0|100,00", "100,00|C");
    for (d, c) in [("D", "C"), ("d", "c"), ("+1", "-1")] {
        let r = run(&text
            .replace("100,00|D", &format!("100,00|{d}"))
            .replace("100,00|C", &format!("100,00|{c}")));
        assert_eq!(r.errors, 0, "{:?}", r.diagnostics);
        assert_eq!(r.totals.balanced, Some(true));
    }
    assert!(has(
        &run(&text.replace("100,00|D", "100,00|X")),
        "SENS_INVALID"
    ));
    assert!(has(
        &run(&text.replace("Montant|Sens", "Debit|Sens")),
        "AMOUNT_COLUMNS"
    ));
}
#[test]
fn missing_or_duplicate_money_headers_never_produce_totals() {
    let r = run(&BASE.replace("Debit|Credit", "Debit|Debit"));
    assert!(has(&r, "HEADER_DUPLICATE"));
    assert!(has(&r, "COLUMN_MISSING"));
    assert!(r.totals.debit.is_none());
}
#[test]
fn trailing_cells_line_endings_and_chunk_boundaries() {
    for ending in ["\n", "\r\n", "\r"] {
        for final_newline in [true, false] {
            let text = if final_newline {
                BASE.replace('\n', ending)
            } else {
                BASE.trim_end_matches('\n').replace('\n', ending)
            };
            for capacity in 1..16 {
                let r = analyze(
                    BufReader::with_capacity(capacity, Cursor::new(text.as_bytes())),
                    NAME,
                    &Options::default(),
                );
                assert_eq!(r.errors, 0, "{ending:?} {capacity}: {:?}", r.diagnostics);
                assert_eq!(r.data_lines, 2);
                assert_eq!(r.totals.debit.as_deref(), Some("100"));
            }
        }
    }
}
#[test]
fn empty_lines_width_and_control_characters() {
    let text = BASE.replacen('\n', "\n\n", 1);
    assert!(has(&run(&text), "ROW_EMPTY"));
    assert!(has(
        &run(&BASE.replacen("AC|Achats", "AC|A\0chats", 1)),
        "CONTROL_CHARACTER"
    ));
    assert!(has(
        &run(&BASE.replacen("AC|Achats", "AC|A\tchats", 1)),
        "CONTROL_CHARACTER"
    ));
    let r = run(&BASE.replacen("AC|Achats", "AC|Achats|extra", 1));
    assert!(has(&r, "COLUMN_COUNT"));
    assert!(r.totals.debit.is_none());
}
#[test]
fn extra_columns_are_information_and_do_not_shift_values() {
    let rows: Vec<_> = BASE
        .lines()
        .enumerate()
        .map(|(i, l)| format!("{l}|{}", if i == 0 { "Complement" } else { "texte" }))
        .collect();
    let r = run(&rows.join("\n"));
    assert_eq!(r.errors, 0);
    assert!(has(&r, "COLUMN_EXTRA"));
    assert_eq!(r.totals.debit.as_deref(), Some("100"));
}
#[test]
fn explicit_encodings_and_invalid_utf8() {
    let text = BASE.replace("Achat fictif", "Électricité €");
    for (encoding, enc) in [
        (Encoding::Windows1252, encoding_rs::WINDOWS_1252),
        (Encoding::Iso885915, encoding_rs::ISO_8859_15),
    ] {
        let (bytes, _, errors) = enc.encode(&text);
        assert!(!errors);
        let r = analyze(
            Cursor::new(bytes.as_ref()),
            NAME,
            &Options {
                encoding,
                ..Options::default()
            },
        );
        assert_eq!(r.errors, 0);
        let wrong = analyze(Cursor::new(bytes.as_ref()), NAME, &Options::default());
        assert_eq!(wrong.status, Status::Incomplete);
        assert!(wrong.totals.debit.is_none());
    }
    let r = analyze(
        Cursor::new([0xff, 0xfe, b'A', 0]),
        NAME,
        &Options::default(),
    );
    assert!(has(&r, "ENCODING_UNSUPPORTED"));
}
#[test]
fn filenames_and_pre2013_scope() {
    for name in [
        "123456789FEC20241231",
        "123456789FEC20241231.txt",
        "123456789fec20240229.csv",
    ] {
        assert!(
            !has(
                &analyze(Cursor::new(BASE), name, &Options::default()),
                "FILENAME"
            ),
            "{name}"
        );
    }
    for name in [
        "ABCFE C20241231.txt",
        "ABCFEC20241231.txt",
        "123456789FEC20240230.txt",
        "123456789FEC20241231junk",
        "123456789FEC20241231.",
        "éééééééééFEC20241231",
    ] {
        assert!(
            has(
                &analyze(Cursor::new(BASE), name, &Options::default()),
                "FILENAME"
            ),
            "{name}"
        );
    }
    let r = analyze(
        Cursor::new(BASE),
        "123456789FEC20121231.txt",
        &Options::default(),
    );
    assert_eq!(r.status, Status::Incomplete);
    assert!(has(&r, "PERIOD_UNSUPPORTED"));
}
#[test]
fn counts_remain_exact_above_historical_limit() {
    let bad = replace_field(BASE, "CompteNum", "AB");
    let header = bad.lines().next().unwrap();
    let line = bad.lines().nth(1).unwrap();
    let mut text = format!("{header}\n");
    for _ in 0..50_001 {
        text.push_str(line);
        text.push('\n');
    }
    let r = analyze(
        Cursor::new(text),
        NAME,
        &Options {
            max_diagnostics: 2,
            ..Options::default()
        },
    );
    assert_eq!(r.warnings, 50_001);
    assert_eq!(r.counts_by_code["ACCOUNT_PREFIX"], 50_001);
    assert_eq!(r.diagnostics.len(), 2);
    assert_eq!(r.counts_by_code["ENTRY_UNBALANCED"], 1);
    assert_eq!(r.diagnostics_omitted, 50_000);
    assert_eq!(r.data_lines, 50_001);
    let r = analyze(
        Cursor::new(bad),
        NAME,
        &Options {
            max_diagnostics: 0,
            ..Options::default()
        },
    );
    assert_eq!(r.warnings, 1);
    assert!(r.diagnostics.is_empty());
}
#[test]
fn bounded_line_size_and_zero_limit() {
    for limit in [0, 1, 100] {
        let r = analyze(
            Cursor::new(BASE),
            NAME,
            &Options {
                max_line_bytes: limit,
                ..Options::default()
            },
        );
        assert_eq!(r.status, Status::Incomplete);
        assert!(r.totals.debit.is_none());
    }
}
#[test]
fn missing_file_and_read_error_are_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let r = analyze_path(dir.path().join(NAME), &Options::default());
    assert_eq!(r.status, Status::Incomplete);
    struct Broken {
        first: bool,
    }
    impl Read for Broken {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.first {
                self.first = false;
                let h = BASE.lines().next().unwrap().to_owned() + "\n";
                buf[..h.len()].copy_from_slice(h.as_bytes());
                Ok(h.len())
            } else {
                Err(io::Error::other("Lecture interrompue"))
            }
        }
    }
    let r = analyze(
        BufReader::new(Broken { first: true }),
        NAME,
        &Options::default(),
    );
    assert_eq!(r.status, Status::Incomplete);
    assert!(has(&r, "INPUT_READ"));
}
#[test]
fn input_bytes_remain_unchanged_and_equal_size_files_are_not_cached() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join(NAME);
    std::fs::write(&p, BASE).unwrap();
    assert_eq!(analyze_path(&p, &Options::default()).errors, 0);
    assert_eq!(std::fs::read(&p).unwrap(), BASE.as_bytes());
    let changed = BASE.replacen("20241231", "20241331", 1);
    assert_eq!(BASE.len(), changed.len());
    std::fs::write(&p, &changed).unwrap();
    assert!(has(&analyze_path(&p, &Options::default()), "DATE_INVALID"));
    assert_eq!(std::fs::read(&p).unwrap(), changed.as_bytes());
}
#[test]
fn json_is_deterministic_and_totals_are_strings() {
    let a = serde_json::to_string(&run(BASE)).unwrap();
    let b = serde_json::to_string(&run(BASE)).unwrap();
    assert_eq!(a, b);
    let v: serde_json::Value = serde_json::from_str(&a).unwrap();
    assert!(v["totals"]["debit"].is_string());
    assert_eq!(v["encoding"], "utf-8");
    assert_eq!(v["status"], "no_errors_detected");
}
