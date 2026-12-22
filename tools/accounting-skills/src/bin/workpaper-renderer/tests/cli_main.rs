// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use crate::{
    cmd_render, cmd_verify_xlsx, load_workpaper, model::Workpaper, parse_render_opts,
    write_atomic_no_symlink, xlsx::render_xlsx,
};
use std::{fs, path::PathBuf};

fn args(items: &[&str]) -> std::vec::IntoIter<String> {
    items
        .iter()
        .map(|s| (*s).to_owned())
        .collect::<Vec<_>>()
        .into_iter()
}

#[test]
fn write_atomic_refuses_directory_and_cleans_up_temp_collision() {
    let dir = tempfile::tempdir().expect("tempdir");
    let err = write_atomic_no_symlink(dir.path(), b"data").expect_err("directory must fail");
    assert!(err.contains("refusing to write non-regular file or symlink"));

    let target = dir.path().join("out.txt");
    let mut temp = target.as_os_str().to_owned();
    temp.push(format!(".{}.tmp", std::process::id()));
    let temp = PathBuf::from(temp);
    fs::write(&temp, b"collision").expect("seed collision file");

    let err = write_atomic_no_symlink(&target, b"data").expect_err("collision must fail");
    assert!(err.contains("failed to write"));
    assert!(!temp.exists());
}

#[test]
fn parse_render_opts_handles_help_format_and_errors() {
    assert!(
        parse_render_opts(args(&["--help"]))
            .expect("help parses")
            .is_none()
    );
    assert!(
        parse_render_opts(args(&["-h"]))
            .expect("short help parses")
            .is_none()
    );
    let err = parse_render_opts(args(&["--input"]))
        .err()
        .expect("missing input path");
    assert!(err.contains("--input requires a path"));

    let err = parse_render_opts(args(&["--input", "--xlsx", "out.xlsx"]))
        .err()
        .expect("flag instead of path");
    assert!(err.contains("--input requires a path"));

    let err = parse_render_opts(args(&["--input", "a.json", "--format"]))
        .err()
        .expect("missing format");
    assert!(err.contains("--format requires json or md"));

    let err = parse_render_opts(args(&["--bogus"]))
        .err()
        .expect("unknown flag");
    assert!(err.contains("unknown argument: --bogus"));

    let opts = parse_render_opts(args(&["--input", "a.txt", "--format", "md", "--docx", "o"]))
        .expect("valid opts")
        .expect("some opts");
    assert_eq!(opts.format.as_deref(), Some("md"));
}

#[test]
fn load_workpaper_reports_missing_file_and_unsupported_format() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("missing.json");
    let err = load_workpaper(&missing, None).expect_err("missing input");
    assert!(err.contains("cannot read input"));

    let txt = dir.path().join("note.txt");
    fs::write(&txt, "# Explicit Markdown\n\nBody.\n").expect("write txt");
    let wp = load_workpaper(&txt, Some("md".to_owned())).expect("explicit md");
    assert_eq!(wp.title, "Explicit Markdown");

    let err = load_workpaper(&txt, Some("yaml".to_owned())).expect_err("bad format");
    assert!(err.contains("unsupported --format 'yaml'"));
}

#[test]
fn cmd_render_and_verify_xlsx_handle_help_report_and_unknown_args() {
    assert_eq!(cmd_render(args(&["--help"])).expect("render help"), 0);
    assert_eq!(cmd_verify_xlsx(args(&["--help"])).expect("verify help"), 0);
    let err = cmd_verify_xlsx(args(&["--unknown"])).expect_err("unknown verify arg");
    assert!(err.contains("unknown argument: --unknown"));

    let dir = tempfile::tempdir().expect("tempdir");
    let xlsx_path = dir.path().join("ok.xlsx");
    let report_path = dir.path().join("report.json");
    let wp = Workpaper {
        title: "Verify CLI".to_owned(),
        ..Default::default()
    };
    let (bytes, _) = render_xlsx(&wp).expect("render xlsx");
    fs::write(&xlsx_path, bytes).expect("write xlsx");

    let code = cmd_verify_xlsx(args(&[
        "--input",
        xlsx_path.to_str().expect("xlsx utf8"),
        "--report",
        report_path.to_str().expect("report utf8"),
    ]))
    .expect("verify with report");
    assert_eq!(code, 0);
    assert!(
        fs::read_to_string(&report_path)
            .expect("read report")
            .contains("\"ok\": true")
    );
}
