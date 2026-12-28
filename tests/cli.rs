use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_qvault"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn all_denials_withhold_results() {
    for (name, reason) in [
        ("unreviewed", "review_required"),
        ("wrong-origin", "wrong_origin"),
        ("wrong-tool", "wrong_tool"),
        ("wrong-handle", "wrong_handle"),
        ("redirect", "redirect"),
        ("extra-text", "unexpected_text"),
        ("revoked", "revoked"),
        ("expired", "expired"),
        ("replay", "already_used"),
    ] {
        let out = run(&["scenario", name]);
        assert_eq!(out.status.code(), Some(2));
        let json = String::from_utf8(out.stdout).unwrap();
        assert!(json.contains(&format!(r#""outcome":"{reason}""#)));
        assert!(json.contains(r#""external_sharing":false,"summary":null"#));
        assert!(out.stderr.is_empty());
    }
}

#[test]
fn approved_case_returns_summary_without_authority_to_share() {
    let out = run(&["scenario", "reviewed"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        concat!(
            r#"{"schema":"qvault.demo.v1","synthetic":true,"scenario":"reviewed","#,
            r#""outcome":"summary_only","external_sharing":false,"#,
            r#""summary":{"build":482,"timeout_seconds":30}}"#
        )
    );
}

#[test]
fn unsupported_values_fail_without_echoing_input() {
    for args in [
        &["scenario", "do-not-echo"][..],
        &["demo", "--html", "do-not-echo"],
        &["demo", "do-not-echo"],
        &["do-not-echo"],
    ] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(64));
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8(out.stderr)
            .unwrap()
            .contains("do-not-echo"));
    }
}

#[test]
fn standalone_demo_matches_the_reviewed_file() {
    let out = run(&["demo", "--html"]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text, include_str!("../demo.html"));
    assert_eq!(text.matches("<details").count(), 10);
    assert_eq!(text.matches("Local read").count(), 1);
    assert_eq!(text.matches("Denied").count(), 9);
    assert!(text.contains("default-src 'none'"));
    for marker in ["<form", "<input", "<script", "http://", "https://", "src="] {
        assert!(!text.contains(marker));
    }
}
