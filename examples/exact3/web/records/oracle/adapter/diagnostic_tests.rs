// Compiled only in the scratch adapter check, alongside the pinned reference.
#[cfg(test)]
mod web_records_live_diag {
    use super::{web_records_original as rust, Path};

    #[test]
    fn refusal() {
        assert_eq!(
            super::refusal(super::IO, "read", "repair"),
            rust::refusal(rust::IO, "read", "repair")
        );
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
        assert_eq!(
            super::compiler_refusal(error(), entry, app),
            rust::compiler_refusal(error(), entry, app)
        );
    }

    #[test]
    fn usage() {
        assert_eq!(
            serde_json::to_vec(&super::usage("missing")).unwrap(),
            serde_json::to_vec(&rust::usage("missing")).unwrap()
        );
    }
}
