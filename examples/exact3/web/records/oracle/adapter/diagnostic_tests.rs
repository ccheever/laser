// Compiled only in the scratch adapter check, alongside the pinned reference.
#[cfg(test)]
mod web_records_live_diag {
    use super::{web_records_original as rust, Path};

    fn check_marker(actual: &exact_diag::Diagnostic, expected: &mut exact_diag::Diagnostic) {
        if std::env::var_os("WEB_RECORDS_MARK").is_some() {
            expected.lost = Some("Xo site is published.".into());
            assert_eq!(actual.lost, expected.lost, "discarded K diagnostic");
        }
    }

    #[test]
    fn refusal() {
        let actual = super::refusal(super::IO, "read", "repair");
        let mut expected = rust::refusal(rust::IO, "read", "repair");
        check_marker(&actual, &mut expected);
        assert_eq!(actual, expected);
    }

    #[test]
    fn compiler_refusal() {
        let error = || contract::CompileError {
            pass: "app",
            id: "x".into(),
            message: "/a: b".into(),
            span: contract_syntax::Span::at(2, 3, 7, 0),
            file: Some(Path::new("app/sub/").into()),
            related: Box::new([]),
        };
        let entry = Path::new("app/entry");
        let app = Path::new("app");
        let actual = super::compiler_refusal(error(), entry, app);
        let mut expected = rust::compiler_refusal(error(), entry, app);
        check_marker(&actual, &mut expected);
        assert_eq!(actual, expected);
    }

    #[test]
    fn usage() {
        let actual = super::usage("missing");
        let mut expected = rust::usage("missing");
        check_marker(&actual.findings[0], &mut expected.findings[0]);
        assert_eq!(
            serde_json::to_vec(&actual).unwrap(),
            serde_json::to_vec(&expected).unwrap()
        );
    }
}

// A one-byte control character renders as six JSON bytes. This crosses
// the last power of two representable in a K slice length.
#[cfg(test)]
#[test]
fn web_records_large_refusal() {
    let message = || "\u{1}".repeat(357_913_950);
    let actual = refusal(IO, message(), "f");
    let expected = web_records_original::refusal(web_records_original::IO, message(), "f");
    assert_eq!(actual.message.len(), 357_913_950);
    assert!(actual == expected, "large diagnostic differs from Rust");
}

// The message alone needs 4,294,967,298 JSON bytes, before the envelope.
#[cfg(test)]
#[test]
fn web_records_large_refusal_over_u32() {
    let message = || "\u{1}".repeat(715_827_883);
    let actual = refusal(IO, message(), "f");
    let expected = web_records_original::refusal(web_records_original::IO, message(), "f");
    assert!(actual == expected, "segmented diagnostic differs from Rust");
}

#[cfg(test)]
#[test]
fn web_records_large_refusal_parts() {
    let entry = Path::new("absent");
    let app = Path::new(".");
    for length in [PART - 1, PART, PART + 1] {
        let msg = "x".repeat(length);
        assert!(
            refusal(IO, "m", &msg)
                == web_records_original::refusal(web_records_original::IO, "m", &msg)
        );
        assert_eq!(
            serde_json::to_vec(&usage(&msg)).unwrap(),
            serde_json::to_vec(&web_records_original::usage(&msg)).unwrap()
        );
    }
    for pass in ["app", "parse"] {
        for suffix in [": fix: more", ":x", "é: ", ": "] {
            let error = || contract::CompileError {
                pass,
                id: "contract-module-target-unsupported".into(),
                message: format!("/{}{suffix}", "a".repeat(PART - 2)),
                span: contract_syntax::Span::at(2, 5, 3, 0),
                file: None,
                related: Box::new([]),
            };
            assert!(
                compiler_refusal(error(), entry, app)
                    == web_records_original::compiler_refusal(error(), entry, app)
            );
        }
    }
    for pass in ["app", "parse"] {
        let error = || contract::CompileError {
            pass,
            id: "x".repeat(PART + 1),
            message: String::new(),
            span: contract_syntax::Span::at(2, 5, 3, 0),
            file: None,
            related: Box::new([]),
        };
        assert!(
            compiler_refusal(error(), entry, app)
                == web_records_original::compiler_refusal(error(), entry, app)
        );
    }
}

#[cfg(test)]
#[test]
fn web_records_answer_parts() {
    let d = refusal(IO, format!("probe{}", "a".repeat(PART)), "fix");
    assert!(d.message.starts_with("Xrobe"), "lost K parts answer");
}

#[cfg(test)]
#[test]
fn web_records_large_refusal_raw_field() {
    let message = || "x".repeat(u32::MAX as usize + 1);
    let actual = refusal(IO, message(), "f");
    let expected = web_records_original::refusal(web_records_original::IO, message(), "f");
    assert!(actual == expected, "full field differs from Rust");
}
