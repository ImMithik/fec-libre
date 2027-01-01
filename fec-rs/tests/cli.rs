use std::{path::Path, process::Command};
fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
        .join("123456789FEC20241231.txt")
}
#[test]
fn cli_json_exit_codes_and_no_debug_output() {
    for (name, code) in [
        ("txt_reference", 0),
        ("txt_date_impossible", 1),
        ("absent", 2),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_fec-libre"))
            .arg(fixture(name))
            .args(["--format", "json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
        assert!(out.stderr.is_empty());
        let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["report_schema"], 1);
    }
}
#[test]
fn help_and_invalid_arguments() {
    let exe = env!("CARGO_BIN_EXE_fec-libre");
    assert!(
        Command::new(exe)
            .arg("--help")
            .output()
            .unwrap()
            .status
            .success()
    );
    for args in [
        vec!["--profile", "WRONG"],
        vec!["--encoding", "unknown"],
        vec!["--max-diagnostics", "-1"],
    ] {
        assert_eq!(
            Command::new(exe)
                .arg(fixture("txt_reference"))
                .args(args)
                .output()
                .unwrap()
                .status
                .code(),
            Some(2)
        );
    }
}
#[test]
fn unicode_paths_and_text_report() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("Comptabilité été");
    std::fs::create_dir(&folder).unwrap();
    let p = folder.join("123456789FEC20241231.txt");
    std::fs::copy(fixture("txt_reference"), &p).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_fec-libre"))
        .arg(p)
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("Aucune erreur détectée"));
    assert!(text.contains("attestation"));
    assert!(text.contains("Comptabilité été"));
}

#[test]
fn xml_cli_reports_format_schema_and_exit_codes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("123456789FEC20241231.xml");
    let valid = include_str!("fixtures/xml_formatA47A-I-VII-1_valide.xml");
    for (xml, expected) in [
        (valid.to_string(), 0),
        (valid.replace("2024-12-31", "2024-02-30"), 1),
        ("<broken>".into(), 2),
    ] {
        std::fs::write(&path, &xml).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_fec-libre"))
            .arg(&path)
            .args(["--format", "json"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(expected));
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["format"], "xml");
        assert_eq!(report["xml_schema"], "formatA47A-I-VII-1.xsd");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), xml);
    }
}
#[test]
fn accounting_findings_and_coverage_are_exported_in_text_and_json() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("123456789FEC20241231.txt");
    let input = std::fs::read_to_string(fixture("txt_reference"))
        .unwrap()
        .replace("100,00|0", "120,00|0");
    std::fs::write(&path, &input).unwrap();
    for format in ["text", "json"] {
        let output = Command::new(env!("CARGO_BIN_EXE_fec-libre"))
            .arg(&path)
            .args(["--format", format])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("ENTRY_UNBALANCED"));
        if format == "json" {
            let r: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(r["accounting"]["entries_checked"], 1);
            assert_eq!(r["accounting"]["status"], "completed");
        } else {
            assert!(text.contains("Contrôles comptables effectués"));
        }
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), input);
}
