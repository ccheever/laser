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
