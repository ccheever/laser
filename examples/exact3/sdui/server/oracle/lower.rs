mod lower {
    use super::{bytes, put, test, ScreenTemplate, StyleSpec};
    use exact_sdui_server::ScreenNode;
    fn span(pool: &mut Vec<u8>, s: &str) -> u64 {
        let p = pool.len() as u64;
        pool.extend(s.as_bytes());
        p | ((s.len() as u64) << 32)
    }
    include!("adapter/tree.rs");
    pub fn cases() {
        use ScreenNode::*;
        let style = StyleSpec {
            surface: Some("card".into()),
            gap: Some("md".into()),
            ..Default::default()
        };
        let text = Text {
            slot: Some("name".into()),
            style: style.clone(),
            text: "Hi🌎".into(),
        };
        let nested = Island {
            slot: "slot".into(),
            component: "comp".into(),
            fallback: Some(Box::new(Row {
                style: Default::default(),
                children: vec![text.clone()],
            })),
            children: vec![Button {
                style: style.clone(),
                slot: Some("save".into()),
                label: "Save".into(),
                action: "store".into(),
            }],
        };
        let mut tree = vec![
            text.clone(),
            Column {
                style: Default::default(),
                children: vec![
                    nested.clone(),
                    Card {
                        style: style.clone(),
                        children: vec![
                            Kpi {
                                slot: Some("amount".into()),
                                style: style.clone(),
                                label: "Total".into(),
                                value: "$3".into(),
                            },
                            DeferredSlot {
                                slot: "later".into(),
                                style: Default::default(),
                                fallback: "...".into(),
                            },
                        ],
                    },
                ],
            },
            nested,
            Row {
                style: Default::default(),
                children: vec![text.clone(), text.clone()],
            },
            Text {
                slot: None,
                style: StyleSpec {
                    tone: Some("bad".into()),
                    ..Default::default()
                },
                text: "x".into(),
            },
            Text {
                slot: None,
                style: Default::default(),
                text: "x".repeat(257),
            },
        ];
        let mut deep = text.clone();
        for i in 0..33 {
            deep = Column {
                style: Default::default(),
                children: vec![deep],
            };
            if i >= 31 {
                tree.push(deep.clone())
            }
        }
        for (i, root) in tree.into_iter().enumerate() {
            let (pool, t) = pack_tree(std::slice::from_ref(&root));
            let tape: Vec<_> = t.iter().flat_map(|w| w.to_le_bytes()).collect();
            let mut slots = vec![];
            let (code, sk, done) =
                match ScreenTemplate::from_root("s", "title", 123, root).compile(17) {
                    Ok(c) => {
                        for (key, id) in &c.slots {
                            slots.extend(id.to_le_bytes());
                            put(&mut slots, key)
                        }
                        (0, c.skeleton_bytes, c.done_bytes)
                    }
                    Err(e) => (
                        match e.code {
                            "DEPTH_EXCEEDED" => 1,
                            "UNKNOWN_STYLE" => 2,
                            "BUDGET_EXCEEDED" => 3,
                            "DUPLICATE_SLOT" => 4,
                            "WIRE_LIMIT" => 5,
                            other => panic!("{}", other),
                        },
                        e.message.into_bytes(),
                        e.fix.unwrap_or_default().into_bytes(),
                    ),
                };
            test(
                "tree",
                i,
                format!(
                    "ss_check_tree(s: {},input: {},code: {code},skeleton: {},done: {},slots: {})",
                    bytes(&pool),
                    bytes(&tape),
                    bytes(&sk),
                    bytes(&done),
                    bytes(&slots)
                ),
            );
        }
    }
}
