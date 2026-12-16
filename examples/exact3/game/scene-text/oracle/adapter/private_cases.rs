
// Temporary unit consumers for two private interfaces. This identical
// module runs in the scratch crate before and after adapter installation.
#[cfg(test)]
mod adapter_private {
    use exact_game_core::authoring::{Description, Member, Node, FORMAT};
    use exact_game_core::data::encode;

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
