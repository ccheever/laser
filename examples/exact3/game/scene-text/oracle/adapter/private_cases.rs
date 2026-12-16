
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
