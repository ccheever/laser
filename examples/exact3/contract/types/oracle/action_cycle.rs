use contract_syntax::{inline, parse_source};

fn main() {
    for (case, statement) in ["n = 1", "again()"].into_iter().enumerate() {
        let source = format!("component App:\n  view:\n    text \"ok\"\ncomponent Child:\n  state n = 0\n  action again:\n    {statement}\n  view:\n    text n\n");
        let file = parse_source(&source, 47).unwrap();
        assert_eq!(file.components.len(), 2);
        let (_, errors) = inline::calls::expand_file(&file);
        assert_eq!(errors.len(), case);
        let checked = contract_types::check(&file, |_| false);
        match checked {
            Ok(_) => assert_eq!(case, 0),
            Err(error) => {
                assert_eq!(case, 1);
                assert_eq!(error.id, "syntax-call-cycle");
                assert_eq!(errors[0].id, error.id);
                assert_eq!(error.span, errors[0].span);
                println!(
                    "{} {} {} {}",
                    error.id, error.span.source_id, error.span.line, error.span.col
                );
            }
        }
        std::fs::write(format!("case{case}"), source).unwrap();
    }
}
