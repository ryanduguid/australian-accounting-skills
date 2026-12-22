// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use serde_json::{Value, json};
use std::{fs, process::Command};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_workpaper-renderer")
}

#[test]
fn cli_render_help_and_error_flags() {
    let help = Command::new(bin())
        .args(["render", "--help"])
        .output()
        .expect("render help");
    assert_eq!(help.status.code(), Some(0));
    assert!(
        String::from_utf8(help.stdout)
            .expect("utf8")
            .contains("workpaper-renderer render")
    );

    let dir = tempfile::tempdir().expect("tempdir");
    let docx_out = dir.path().join("out.docx");
    let docx_str = docx_out.to_str().expect("docx utf8");

    let cases: [(&[&str], &str); 5] = [
        (&["render", "--input"], "--input requires a path"),
        (
            &["render", "--input", "--docx", docx_str],
            "--input requires a path",
        ),
        (
            &["render", "--input", "a.json", "--format"],
            "--format requires json or md",
        ),
        (&["render", "--unknown"], "unknown argument: --unknown"),
        (
            &["render", "--input", "nonexistent.json", "--docx", docx_str],
            "cannot read input",
        ),
    ];
    for (args, needle) in cases {
        let out = Command::new(bin()).args(args).output().expect("run");
        assert_eq!(out.status.code(), Some(1), "args: {args:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(needle),
            "args: {args:?}"
        );
    }
}

#[test]
fn cli_render_format_override_and_bare_filename() {
    let dir = tempfile::tempdir().expect("tempdir");
    let note = dir.path().join("note.txt");
    fs::write(&note, "# Custom Format\n\nSummary line.\n").expect("write note");
    let docx = dir.path().join("note.docx");

    let bad_fmt = Command::new(bin())
        .args([
            "render",
            "--input",
            note.to_str().expect("note"),
            "--format",
            "yaml",
            "--docx",
            docx.to_str().expect("docx"),
        ])
        .output()
        .expect("bad format");
    assert_eq!(bad_fmt.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad_fmt.stderr).contains("unsupported --format 'yaml'"));

    let ok_fmt = Command::new(bin())
        .current_dir(dir.path())
        .args([
            "render",
            "--input",
            "note.txt",
            "--format",
            "md",
            "--docx",
            "bare.docx",
        ])
        .output()
        .expect("bare filename");
    assert_eq!(ok_fmt.status.code(), Some(0));
    assert!(dir.path().join("bare.docx").exists());
}

#[test]
fn cli_render_refuses_directory_output() {
    let dir = tempfile::tempdir().expect("tempdir");
    let note = dir.path().join("note.md");
    fs::write(&note, "# Dir Target\n").expect("write note");
    let outdir = dir.path().join("outdir");
    fs::create_dir(&outdir).expect("mkdir");

    let out = Command::new(bin())
        .args([
            "render",
            "--input",
            note.to_str().expect("note"),
            "--docx",
            outdir.to_str().expect("outdir"),
        ])
        .output()
        .expect("dir target");
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("refusing to write non-regular file or symlink")
    );
}

#[test]
fn cli_verify_xlsx_help_and_unknown_arg() {
    let help = Command::new(bin())
        .args(["verify-xlsx", "--help"])
        .output()
        .expect("verify help");
    assert_eq!(help.status.code(), Some(0));
    assert!(
        String::from_utf8(help.stdout)
            .expect("utf8")
            .contains("workpaper-renderer verify-xlsx")
    );

    let unknown = Command::new(bin())
        .args(["verify-xlsx", "--bogus"])
        .output()
        .expect("verify unknown");
    assert_eq!(unknown.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("unknown argument: --bogus"));
}

#[test]
fn cli_verify_xlsx_writes_report_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let input = dir.path().join("in.json");
    let xlsx = dir.path().join("in.xlsx");
    let report_path = dir.path().join("verify-report.json");
    let body = serde_json::to_vec(&json!({"title": "Check"})).expect("json");
    fs::write(&input, body).expect("write json");

    let rendered = Command::new(bin())
        .args([
            "render",
            "--input",
            input.to_str().expect("in"),
            "--xlsx",
            xlsx.to_str().expect("xlsx"),
        ])
        .output()
        .expect("render");
    assert_eq!(rendered.status.code(), Some(0));

    let verified = Command::new(bin())
        .args([
            "verify-xlsx",
            "--input",
            xlsx.to_str().expect("xlsx"),
            "--report",
            report_path.to_str().expect("report"),
        ])
        .output()
        .expect("verify");
    assert_eq!(verified.status.code(), Some(0));
    let parsed: Value =
        serde_json::from_slice(&fs::read(&report_path).expect("read report")).expect("json");
    assert_eq!(parsed["ok"], true);
}

#[cfg(unix)]
#[test]
fn cli_render_reports_stdout_error_on_dev_full() {
    let Ok(full) = fs::OpenOptions::new().write(true).open("/dev/full") else {
        return;
    };
    let dir = tempfile::tempdir().expect("tempdir");
    let input = dir.path().join("in.json");
    let docx = dir.path().join("out.docx");
    fs::write(&input, r#"{"title":"Stdout Error"}"#).expect("write json");

    let out = Command::new(bin())
        .args([
            "render",
            "--input",
            input.to_str().expect("in"),
            "--docx",
            docx.to_str().expect("docx"),
        ])
        .stdout(std::process::Stdio::from(full))
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn render")
        .wait_with_output()
        .expect("wait render");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("stdout error:"));
}
