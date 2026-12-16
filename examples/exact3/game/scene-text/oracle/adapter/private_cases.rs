
// Temporary unit consumers for private interfaces. This identical
// module runs in the scratch crate before and after adapter installation.
#[cfg(test)]
mod adapter_private {
    use exact_game_core::authoring::{Description, Member, Node, FORMAT};
    use exact_game_core::data::encode;

    #[test]
    fn continued_lexeme() {
        use crate::lex::{lex, Tok};
        let text = format!("(\n\"{}\"\n)\nx", "λ".repeat(70000));
        let mut faults = vec![];
        let tokens = lex(&text, &mut faults, crate::Seeds::default());
        assert!(faults.is_empty());
        assert_eq!(tokens.len(), 7);
        assert_eq!(tokens[1].span, (2, 140004));
        assert_eq!(tokens[1].tok, Tok::Str("λ".repeat(70000)));
        assert_eq!(tokens[4].tok, Tok::Word("x".into()));
        assert_eq!((tokens[4].at.line,tokens[4].at.col), (4,1));
        assert_eq!(tokens[4].span, (text.len()-1,text.len()));
        assert_eq!(tokens[6].tok, Tok::End);
    }

    #[test]
    fn identifier_boundaries() {
        for word in ["a", "A1", "_", "Z_09"] {
            assert!(crate::parse::is_ident(word), "{word:?}");
        }
        for word in ["", "0", "a.", "ä", "a\0", "a::b"] {
            assert!(!crate::parse::is_ident(word), "{word:?}");
        }
    }

    #[test]
    fn optional_quoted_strings() {
        use crate::resident::{opt, q};
        assert_eq!(opt(None), "null");
        assert_eq!(opt(Some("")), "\"\"");
        assert_eq!(q("a\"λ\\\n\0"), "\"a\\\"λ\\\\\\u000a\\u0000\"");
        let input = "\u{1f}xλ".repeat(500);
        assert_eq!(opt(Some(&input)), format!("\"{}\"", "\\u001fxλ".repeat(500)));
    }

    #[test]
    fn inherited_controls() {
        use exact_game_core::authoring::Form;
        let inner = Member { name: "amount".into(), node: 0, ..Member::default() };
        let outer = Member { name: "nested".into(), node: 1, defaulted: true,
                             default: vec![7], ..Member::default() };
        let description = Description {
            format: FORMAT, hz: 60, chance: 0,
            lists: vec![], columns: vec![], tools: vec![], assets: vec![],
            nodes: vec![Node::Leaf(1),
                Node::Record(1, vec!["Inner".into(), "a::Inner".into()], Form::Named, vec![inner]),
                Node::Record(2, vec!["Outer".into(), "a::Outer".into()], Form::Named, vec![outer])],
        };
        let desc = crate::Desc::read(&description.export()).unwrap();
        for (text, source, value, written) in [
            ("{}", true, "7", "null"),
            ("{nested: {amount: 9}}", false, "9", "null"),
            ("{nested: {amount: 9}}", true, "9", "\"9\""),
        ] {
            let row = crate::parse::parsed_value(text).unwrap();
            let fields = crate::describe::fields(&desc, 2, Some(&row), text, source);
            let child = fields.split_once("\"fields\":[{\"name\":\"amount\"").unwrap().1;
            assert!(child.contains(&format!("\"value\":\"{value}\",\"written\":{written},")), "{child}");
        }
    }

    #[test]
    fn default_strings_and_colours() {
        let description = Description {
            format: FORMAT, hz: 60, chance: 0,
            lists: vec![], columns: vec![], tools: vec![], assets: vec![],
            nodes: vec![Node::Str(None), Node::Leaf(1), Node::Array { item: 1, n: 3 }],
        };
        let desc = crate::Desc::read(&description.export()).unwrap();
        for (node, unit, default, expected) in [
            (0, "", encode(&"a\"λ\\\n".to_owned()), "\"a\\\"λ\\\\\\u{a}\""),
            (0, "", encode(&String::new()), "\"\""),
            (2, "srgb8", vec![0, 127, 255], "#007fff"),
        ] {
            let m = Member { node, unit: unit.into(), default, defaulted: true, ..Member::default() };
            assert_eq!(crate::describe::default_text(&desc, &m).as_deref(), Some(expected));
        }
    }
}
