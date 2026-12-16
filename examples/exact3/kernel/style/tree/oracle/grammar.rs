include!("tree_reference.inc");

fn check(t: &StyleTree, g: &Graph, seq: u32, id: u32) {
    let node = t.node(id);
    let got = g.get(id);
    assert_eq!(node.is_some(), got.is_some(), "lookup op {seq} id {id}");
    if let (Some(n), Some(v)) = (node, got) {
        let i = v.idx as usize;
        assert_eq!(
            (
                v.id,
                v.nodeType,
                v.isRoot != 0,
                g.parent(i).map(|p| g.record(p).id)
            ),
            (n.id, n.node_type as u32, n.is_root, n.parent),
            "view op {seq} id {id}"
        );
        assert_eq!(g.children(i), n.children(), "children op {seq} id {id}");
        assert_eq!(
            (v.style, v.props),
            (v.idx + 1, v.idx + 1),
            "payload op {seq}"
        );
        assert_eq!(
            k::ks_tree_inline(
                v.nodeType,
                g.parent(i).map_or(u32::MAX, |p| g.record(p).nodeType)
            )
            .unwrap(),
            n.is_inline_run(),
            "inline op {seq}"
        );
    }
}
fn walk(t: &StyleTree, g: &Graph, seq: u32) {
    assert_eq!(t.roots(), &g.roots[..g.head[2] as usize], "roots op {seq}");
    let rust: Vec<_> = t.preorder_nodes().iter().map(|n| n.id).collect();
    let host: Vec<_> = g.order().iter().map(|&idx| g.record(idx).id).collect();
    assert_eq!(rust, host, "preorder op {seq}");
}
fn main() {
    let mut seed = 0x67ab_0921_d51d_2c19;
    let mut t = StyleTree::new();
    let mut g = Graph::default();
    let mut ok = 0;
    let mut refused = 0;
    let mut found = 0;
    let mut words = Vec::new();
    let mut comparisons = 0;
    let mut size = 0;
    for seq in 0..1_000_000u32 {
        if seq % 96 == 0 {
            t = StyleTree::new();
            g = Graph::default();
            size = 0;
            words = (0..24)
                .map(|i| match i {
                    0 => 0,
                    1 => u32::MAX,
                    _ => next(&mut seed),
                })
                .collect()
        }
        let tag = match next(&mut seed) % 12 {
            0..=3 => 0,
            4 => 1,
            5 => 2,
            6..=9 => 3,
            _ => 4,
        };
        let at = (next(&mut seed) % 24) as usize;
        let id = words[at];
        let kind = next(&mut seed) % 8;
        let mut kids = Vec::new();
        if tag == 3 && at + 1 < words.len() {
            for _ in 0..next(&mut seed) % 5 {
                kids.push(words[at + 1 + next(&mut seed) as usize % (words.len() - at - 1)]);
            }
        }
        let existed = t.node(id).is_some();
        let expected = t.apply(&[operation(tag, id, kind, &kids)]);
        let actual = g.push(tag, id, kind, &kids);
        assert_eq!(
            actual.as_ref().err(),
            expected.as_ref().err(),
            "op {seq} tag {tag} id {id} {kids:?}"
        );
        if let Ok((action, slot)) = actual {
            ok += 1;
            if tag == 0 && !existed {
                size += 1
            }
            assert_eq!(
                action,
                match tag {
                    0 if !existed => 1,
                    0 => 2,
                    1 => 3,
                    2 => 4,
                    _ => 5,
                },
                "action op {seq}"
            );
            assert_eq!(g.record(slot).id, id, "slot op {seq}");
        } else {
            refused += 1
        }
        assert_eq!(g.head[0], size, "size op {seq}");
        check(&t, &g, seq, id);
        if seq % 19 == 0 {
            for &child in &words {
                check(&t, &g, seq, child)
            }
            walk(&t, &g, seq);
        }
        let key = match next(&mut seed) % 5 {
            0 => "",
            1 => "node",
            2 => "node\n",
            3 => "Node",
            _ => "树",
        };
        let text = t.node(id).and_then(|n| n.props.str(PropId::TestId));
        assert_eq!(
            Graph::matches(text, key),
            text == Some(key),
            "query op {seq}"
        );
        found += usize::from(text == Some(key));
        comparisons += 1;
    }
    let mut t = StyleTree::new();
    let mut g = Graph::default();
    let mut put = |tag, id, kids: &[u32]| {
        t.apply(&[operation(tag, id, 0, kids)]).unwrap();
        g.push(tag, id, 0, kids).unwrap();
    };
    for id in 0..2048 {
        put(0, id, &[])
    }
    let many: Vec<_> = (0..65537).map(|i| 1 + i % 2047).collect();
    put(3, 0, &many);
    put(4, 0, &[]);
    walk(&t, &g, 1_000_000);
    check(&t, &g, 1_000_000, 0);
    let (props, replacements, misses) = attributes();
    println!("{ok} {refused} {comparisons} {found} {} {props} {replacements} {misses}", many.len());
}

fn attributes() -> (usize, usize, usize) {
    let mut seed = 0x746e_b213_4623_aa97;
    let mut rust = PropList::new();
    let mut actual = Attributes::default();
    let mut count = 0;
    let mut replacements = 0;
    let mut misses = 0;
    let long = "x".repeat(4096);
    let texts = ["", "a\0b", "🦀", "e\u{301}", "\r\n\t", "東京", &long];
    for step in 0..1_000_000 {
        if step % 257 == 0 {
            rust = PropList::new();
            actual = Attributes::default();
        }
        let pick = |x: u32| PropId::ALL[x as usize % PropId::ALL.len()];
        let key = pick(next(&mut seed));
        let n = next(&mut seed);
        let bits = u64::from(n) << 32 | u64::from(next(&mut seed));
        let value = match n & 3 {
            0 => PropValue::from(texts[(n >> 2) as usize % texts.len()]),
            1 => PropValue::Bool(n & 4 != 0),
            2 => PropValue::Int(bits as i64),
            _ => PropValue::Float(f64::from_bits(bits & 0xffef_ffff_ffff_ffff)),
        };
        replacements += usize::from(rust.set(key, value.clone()).is_some());
        actual.set(key, &value);
        let query = if step & 1 == 0 { key } else { pick(next(&mut seed)) };
        let row = actual.get(query);
        let expected = rust.get(query);
        misses += usize::from(expected.is_none());
        let matched = match (expected, row) {
            (None, None) => true,
            (Some(PropValue::Str(s)), Some(v)) => v.tag == 0 && v.bits == s.len() as u64
                && actual.str(query) == Some(s.as_str()),
            (Some(PropValue::Bool(b)), Some(v)) => v.tag == 1 && actual.bool(query) == Some(*b),
            (Some(PropValue::Int(i)), Some(v)) => v.tag == 2 && v.bits == *i as u64,
            (Some(PropValue::Float(f)), Some(v)) => v.tag == 3 && v.bits == f.to_bits(),
            _ => false,
        };
        assert!(matched, "attribute {step} {key:?} {value:?}, query {query:?}, expected {expected:?}");
        if step % 31 == 0 {
            assert_eq!(actual.borrow(), &rust, "loan {step} {key:?} {value:?}");
        }
        count += 1;
    }
    (count, replacements, misses)
}
