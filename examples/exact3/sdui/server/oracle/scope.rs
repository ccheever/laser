mod scope {
    use super::{bytes, test};
    use exact_sdui_server::{ScreenNode, StyleSpec};
    fn span(pool: &mut Vec<u8>, s: &str) -> u64 {
        let p = pool.len() as u64;
        pool.extend(s.as_bytes());
        p | ((s.len() as u64) << 32)
    }
    include!("adapter/tree.rs");
    fn words(t: &[u64]) -> String {
        bytes(&t.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
    }
    pub fn cases() {
        use ScreenNode::*;
        let style = StyleSpec {
            surface: Some("card".into()),
            tone: Some("accent".into()),
            ..StyleSpec::default()
        };
        let text = Text {
            style: style.clone(),
            text: "Hi🌎".into(),
            slot: None,
        };
        let pre = Text {
            style: StyleSpec::default(),
            text: "x".into(),
            slot: None,
        };
        let name = Some("name".into());
        let group = vec![
            text.clone(),
            Card {
                style: style.clone(),
                children: vec![text.clone()],
            },
        ];
        let slot = "slot".to_string();
        let nodes = [
            Column {
                children: group.clone(),
                style: style.clone(),
            },
            Row {
                children: group.clone(),
                style: style.clone(),
            },
            Card {
                children: group.clone(),
                style: style.clone(),
            },
            text.clone(),
            Text {
                style: style.clone(),
                text: "Hi🌎".into(),
                slot: name.clone(),
            },
            Kpi {
                style: style.clone(),
                label: "Total".into(),
                value: "£80".into(),
                slot: name.clone(),
            },
            Button {
                style: style.clone(),
                slot: None,
                label: "Save".into(),
                action: "write".into(),
            },
            Button {
                style: style.clone(),
                slot: name.clone(),
                label: "Save".into(),
                action: "write".into(),
            },
            Island {
                slot: slot.clone(),
                component: "comp".into(),
                fallback: Some(Box::new(text.clone())),
                children: group.clone(),
            },
            DeferredSlot {
                slot,
                fallback: "...".into(),
                style: style.clone(),
            },
            Row {
                children: group.clone(),
                style,
            },
        ];
        for (op, node) in nodes.into_iter().enumerate() {
            let (out, rows) = pack_tree(&[pre.clone(), node.clone()]);
            let mut children = if op <= 2 || op == 8 {
                group.clone()
            } else {
                Vec::new()
            };
            if op == 8 {
                children.insert(0, text.clone())
            }
            if op == 10 {
                children.push(node.clone())
            }
            let (body, kids) = pack_tree(&children);
            let (mut head, fields) = pack_tree(&[node]);
            head.truncate(head.len() - body.len());
            let h = if op == 10 { &[][..] } else { &fields[3..12] };
            let (prefix, seed) = pack_tree(std::slice::from_ref(&pre));
            test("scope",op,format!("ss_check_scope(op: {op},fb: {},prefix: {},seed: {},head: {},fields: {},body: {},kids: {},count: {},expected: {},table: {})",op==8,bytes(&prefix),words(&seed),bytes(&head),words(h),bytes(&body),words(&kids),children.len(),bytes(&out),words(&rows)));
        }
    }
}
