// SPDX-License-Identifier: CECILL-2.1
use super::{
    state::{self, Filter, State},
    theme,
    view::DesktopApp,
};
use crate::{Options, Profile, Severity, Status, analyze_path};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
        .join("123456789FEC20241231.txt")
}
fn finish(state: &mut State) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while state.busy() {
        state.poll();
        assert!(Instant::now() < deadline, "Analyse bloquée");
        std::thread::sleep(Duration::from_millis(1));
    }
}
#[test]
fn background_results_are_the_same_as_the_engine_for_all_profiles() {
    for (profile, name) in [
        (Profile::BIC, "txt_date_impossible"),
        (Profile::COM, "txt_reference_com"),
        (Profile::BAT, "txt_reference_bat"),
        (Profile::BNCT, "txt_reference_bnct"),
    ] {
        let mut state = State::default();
        assert!(state.select(vec![fixture(name)]));
        state.profile = profile;
        state.start();
        finish(&mut state);
        let options = Options {
            profile,
            max_diagnostics: 10_000,
            ..Options::default()
        };
        assert_eq!(
            serde_json::to_value(state.report.as_ref().unwrap()).unwrap(),
            serde_json::to_value(analyze_path(fixture(name), &options)).unwrap()
        );
    }
}
#[test]
fn cancellation_wins_even_if_worker_finished_and_no_stale_result_survives() {
    let mut state = State::default();
    state.select(vec![fixture("txt_reference")]);
    state.start();
    state.cancel();
    finish(&mut state);
    assert!(state.report.is_none());
    assert!(state.message.unwrap().contains("annulée"));
}
#[test]
fn new_file_and_settings_invalidate_old_results() {
    let mut state = State::default();
    state.select(vec![fixture("txt_reference")]);
    state.start();
    finish(&mut state);
    assert_eq!(state.report.as_ref().unwrap().errors, 0);
    state.profile = Profile::BAT;
    state.settings_changed();
    assert!(state.report.is_none());
    state.select(vec![fixture("txt_date_impossible")]);
    state.profile = Profile::BIC;
    state.start();
    finish(&mut state);
    assert!(state.report.as_ref().unwrap().errors > 0);
    state.reset();
    assert!(state.report.is_none());
    assert!(state.path.is_none());
}
#[test]
fn refuses_multiple_files_folders_and_selection_during_analysis() {
    let mut state = State::default();
    assert!(!state.select(vec![fixture("txt_reference"), fixture("txt_tab")]));
    assert!(state.path.is_none());
    assert!(!state.select(vec![fixture("txt_reference").parent().unwrap().into()]));
    state.select(vec![fixture("txt_reference")]);
    state.start();
    assert!(!state.select(vec![fixture("txt_tab")]));
    state.cancel();
    finish(&mut state);
    assert_eq!(state.path, Some(fixture("txt_reference")));
}
#[test]
fn vanished_input_is_failure_not_a_clean_report() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("123456789FEC20241231.txt");
    std::fs::copy(fixture("txt_reference"), &path).unwrap();
    let mut state = State::default();
    state.select(vec![path.clone()]);
    std::fs::remove_file(path).unwrap();
    state.start();
    finish(&mut state);
    assert!(state.report.is_none());
    assert!(state.message.unwrap().contains("Impossible"));
}
#[test]
fn filters_and_search_keep_severity_field_message_and_line_searchable() {
    let report = analyze_path(fixture("txt_date_impossible"), &Options::default());
    let d = &report.diagnostics[0];
    assert_eq!(d.severity, Severity::Error);
    assert!(state::matches(d, Filter::Errors, "2"));
    assert!(state::matches(d, Filter::All, "ecrituredate"));
    assert!(state::matches(d, Filter::All, "calendrier"));
    assert!(!state::matches(d, Filter::Warnings, ""));
    assert!(!state::matches(d, Filter::Information, ""));
    assert!(!state::matches(d, Filter::All, "inexistant"));
}
#[test]
fn exports_text_and_json_and_never_overwrites_source_or_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("123456789FEC20241231.txt");
    std::fs::copy(fixture("txt_date_impossible"), &input).unwrap();
    let before = std::fs::read(&input).unwrap();
    let report = analyze_path(&input, &Options::default());
    assert!(state::export_new(&input, &report, false).is_err());
    assert_eq!(std::fs::read(&input).unwrap(), before);
    let json = dir.path().join("rapport.json");
    state::export_new(&json, &report, true).unwrap();
    let exported: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&json).unwrap()).unwrap();
    assert_eq!(exported["status"], "errors_detected");
    assert!(state::export_new(&json, &report, true).is_err());
    let txt = dir.path().join("rapport.txt");
    state::export_new(&txt, &report, false).unwrap();
    assert_eq!(std::fs::read_to_string(txt).unwrap(), report.text());
}
#[cfg(unix)]
#[test]
fn export_does_not_follow_symlink_to_input() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rapport.txt");
    std::os::unix::fs::symlink(fixture("txt_reference"), &path).unwrap();
    assert!(
        state::export_new(
            &path,
            &analyze_path(fixture("txt_reference"), &Options::default()),
            false
        )
        .is_err()
    );
}
#[test]
fn headless_ui_renders_empty_busy_results_and_filters_at_two_sizes() {
    let ctx = eframe::egui::Context::default();
    theme::configure(&ctx);
    let mut app = DesktopApp::default();
    for size in [[720.0, 560.0], [1100.0, 760.0]] {
        let raw = eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                eframe::egui::Pos2::ZERO,
                size.into(),
            )),
            ..Default::default()
        };
        let output = ctx.run(raw.clone(), |ctx| app.draw(ctx));
        assert!(!output.shapes.is_empty());
        let mut dropped = raw.clone();
        dropped.dropped_files = vec![eframe::egui::DroppedFile {
            path: Some(fixture("txt_date_impossible")),
            ..Default::default()
        }];
        let _ = ctx.run(dropped, |ctx| app.draw(ctx));
        finish(&mut app.state);
        assert_eq!(
            app.state.report.as_ref().unwrap().status,
            Status::ErrorsDetected
        );
        app.query = "ecrituredate".into();
        app.filter = Filter::Errors;
        let output = ctx.run(raw, |ctx| app.draw(ctx));
        assert!(!output.shapes.is_empty());
        app.state.reset();
    }
}

#[test]
fn xml_drop_runs_in_background_and_renders_schema_and_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("123456789FEC20241231.xml");
    let source = include_bytes!("../../tests/fixtures/xml_formatA47A-I-VII-1_date_impossible.xml");
    std::fs::write(&path, source).unwrap();
    let mut app = DesktopApp::default();
    let ctx = eframe::egui::Context::default();
    theme::configure(&ctx);
    let raw = eframe::egui::RawInput {
        dropped_files: vec![eframe::egui::DroppedFile {
            path: Some(path.clone()),
            ..Default::default()
        }],
        ..Default::default()
    };
    let _ = ctx.run(raw, |ctx| app.draw(ctx));
    finish(&mut app.state);
    let report = app.state.report.as_ref().unwrap();
    assert_eq!(report.format, "xml");
    assert_eq!(report.status, Status::ErrorsDetected);
    assert!(report.xml_schema.is_some());
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.field.as_deref() == Some("EcritureDate"))
    );
    let output = ctx.run(Default::default(), |ctx| app.draw(ctx));
    assert!(!output.shapes.is_empty());
    assert_eq!(std::fs::read(path).unwrap(), source);
}
#[test]
fn accounting_errors_are_visible_after_background_analysis() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("123456789FEC20241231.txt");
    let input = std::fs::read_to_string(fixture("txt_reference"))
        .unwrap()
        .replace("100,00|0", "120,00|0");
    std::fs::write(&path, &input).unwrap();
    let mut app = DesktopApp::default();
    app.state.select(vec![path]);
    app.state.start();
    finish(&mut app.state);
    let report = app.state.report.as_ref().unwrap();
    assert_eq!(report.status, Status::ErrorsDetected);
    assert_eq!(report.accounting.entries_checked, 1);
    app.query = "ENTRY_UNBALANCED".into();
    app.filter = Filter::Errors;
    let ctx = eframe::egui::Context::default();
    theme::configure(&ctx);
    let output = ctx.run(Default::default(), |ctx| app.draw(ctx));
    assert!(!output.shapes.is_empty());
    assert!(
        app.state
            .report
            .as_ref()
            .unwrap()
            .diagnostics
            .iter()
            .any(|d| state::matches(d, Filter::Errors, "entry_unbalanced"))
    );
}
