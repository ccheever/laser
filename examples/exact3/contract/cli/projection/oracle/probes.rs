// Probe reader inputs directly. Some bytecode (e.g. a missing return)
// cannot come through the parser, but the public reader accepts a Code.
use crate::{mount, record, resolved_use};
use exact_plan::*;
use reference::{ComponentTier, compile_at_tier};
fn append(p: &mut Plan, b: &[u8]) -> Code {
    let c = Code {
        offset: p.code.len() as u32,
        len: b.len() as u32,
    };
    p.code.to_mut().extend(b);
    c
}
fn derive(id: u32) -> Vec<u8> {
    let mut v = vec![7];
    v.extend(id.to_le_bytes());
    v
}
fn wrap(p: &mut Plan, parent: Option<ArmsId>, kind: RegionKind, b: &[u8]) -> ArmsId {
    let mut region = p.regions[0].clone();
    region.kind = kind;
    region.arm = parent;
    region.parent = None;
    region.subject = append(p, b);
    let id = ArmsId(p.arms.len() as u32);
    p.arms.push(ArmsRow {
        region: RegionsId(p.regions.len() as u32),
    });
    p.regions.push(region);
    id
}
fn alias(mode: u32) {
    let mut p = compile_at_tier(include_str!("badge.contract"), ComponentTier::Defs).unwrap();
    let def = p.component_defs[0].clone();
    let id = def.props.start;
    let mut body = derive(id);
    let mut probe = vec![10, 0, 0, 40];
    let mut parent = Some(def.arm);
    let mut kind = RegionKind::Each;
    match mode {
        0 | 1 | 2 => {
            body.extend([14, if mode == 1 { 2 } else { 1 }, 0, 0, 0, 40]);
            if mode == 2 {
                parent = None
            }
        }
        3 => {
            body.extend([5, 40]);
            probe[0] = 11;
            kind = RegionKind::Match;
        }
        4 => {
            body.extend([14, 1, 0, 0, 0, 40]);
            parent = Some(wrap(&mut p, parent, kind, &body));
            body = vec![10, 0, 0, 14, 1, 0, 0, 0, 40];
        }
        5 => {
            body.extend([14, 1, 0, 0, 0, 40]);
            parent = Some(wrap(&mut p, parent, kind, &body));
            body = vec![4, 40];
            probe[1] = 1;
        }
        6 => {
            let mut d = p.derives[id as usize].clone();
            body.push(40);
            d.body = append(&mut p, &body);
            probe = derive(p.derives.len() as u32);
            probe.push(40);
            p.derives.push(d);
        }
        7 => {
            probe = derive(id);
            probe.push(4);
        }
        8 => {
            probe = derive(id);
            probe.push(40);
            p.strings.set(p.derives[id as usize].name.0 as usize, "x:y");
        }
        9 => {
            probe = derive(id);
            probe.push(40);
            p.strings
                .set(p.derives[id as usize].name.0 as usize, "scope::x:y");
        }
        11..=13 => {
            probe = derive(id);
            probe.push(40);
            let name = ["scope::", "scope::x", "scope:"][(mode - 11) as usize];
            p.strings.set(p.derives[id as usize].name.0 as usize, name);
        }
        // A bound Option cannot discharge a List constructor, or vice versa.
        14 => body.extend([5, 40]),
        15 => {
            kind = RegionKind::Match;
            probe[0] = 11;
            body.extend([14, 1, 0, 0, 0, 40]);
        }
        _ => probe = vec![],
    }
    let code = append(&mut p, &probe);
    let arm = wrap(&mut p, parent, kind, &body);
    let views = reference::resolved_use::UseViews::new(&p);
    let n = views
        .nodes()
        .find(|n| n.use_id == Some(ComponentUsesId(0)))
        .unwrap();
    let want = n.argument_alias_in(code, Some(arm));
    let k = resolved_use::UseViews::new(&p);
    let node = k.resolve(n.node, n.use_id).unwrap();
    assert_eq!(
        node.argument_alias_in(code, Some(arm)),
        want,
        "alias mode {mode}"
    );
    if (11..=13).contains(&mode) {
        assert_eq!(
            want.map(|(s, _)| s),
            [Some(""), Some("x"), None][(mode - 11) as usize]
        );
    }
    let mut out = vec![];
    if let Some((name, c)) = want {
        out.extend([c.offset, c.len]);
        out.extend(name.bytes().map(u32::from));
    }
    record(
        "aliases.tsv",
        format!(
            "{:?}\t{:?}\t{}\t{}\t{}\t{}\t{out:?}",
            k.words, k.bytes, node.raw[1], code.offset, code.len, arm.0
        ),
    );
    if [0, 1, 3, 4, 5].contains(&mode) {
        let site = n.node;
        p.nodes.to_mut()[site.0 as usize].arm = Some(arm);
        let first = p.node(site).bindings.start;
        p.bindings.to_mut()[first as usize].expr = code;
        mount(&p);
    }
}
pub fn cases() {
    // The two-element subject must not give its first item to the text node.
    let each = reference::compile(
        r#"component App
  view
    column
      for x in ["a", "b"] key=x
        text "t" testId=x
      for y in ["c"] key=y
        text "s" testId=y
"#,
    )
    .unwrap();
    let ids: Vec<_> = reference::resolved_use::UseViews::new(&each)
        .nodes()
        .map(|n| n.test_id())
        .collect();
    assert_eq!(ids, [None, None, Some("c".into())]);
    mount(&each);

    // A typed empty list cannot supply an item either. Replace only the
    // subject program so the existing item read and binding stay live.
    let mut empty = each.clone();
    let arm = empty.node(NodesId(2)).arm.unwrap();
    let region = empty.arm(arm).region;
    let list = append(&mut empty, &[14, 0, 0, 0, 0, 40]);
    empty.regions[region.0 as usize].subject = list;
    let views = reference::resolved_use::UseViews::new(&empty);
    assert_eq!(views.resolve(NodesId(2), None).unwrap().test_id(), None);
    mount(&empty);

    // An inline node becomes private only if the slot owns its region.
    let mut p = compile_at_tier(include_str!("badge.contract"), ComponentTier::Defs).unwrap();
    let own = wrap(&mut p, None, RegionKind::When, &[]);
    let other = wrap(&mut p, None, RegionKind::When, &[]);
    let same = ArmsId(p.arms.len() as u32);
    p.arms.push(ArmsRow {
        region: p.arm(own).region,
    });
    p.nodes.to_mut()[0].arm = Some(own);
    for slot_arm in [None, Some(other), Some(own), Some(same)] {
        let mut plan = p.clone();
        plan.component_use_frames.push(ComponentUseFramesRow {
            use_id: ComponentUsesId(0),
            action_args: ComponentUseActionsRange { start: 0, len: 0 },
            slot_arm,
        });
        let r = reference::resolved_use::UseViews::new(&plan);
        let visible = slot_arm.is_none() || slot_arm == Some(other);
        assert_eq!(r.resolve(NodesId(0), None).is_some(), visible);
        mount(&plan);
    }
    for mode in 0..=15 {
        alias(mode)
    }
    let plan = reference::compile("component App\n  view\n    text \"v\" testId=\"a\"\n").unwrap();
    let mut num = vec![0];
    num.extend(1.5f64.to_le_bytes());
    let mut zero = vec![0];
    zero.extend(0f64.to_le_bytes());
    let mut codes = vec![
        vec![],
        vec![40],
        vec![3, 40],
        vec![4, 40],
        vec![1, 1, 5, 40],
        vec![1, 0, 14, 1, 0, 0, 0, 40],
        vec![3, 32, 40],
        vec![1, 1, 5, 32, 40],
        vec![38, 0, 0, 40],
        vec![39, 40],
        vec![1, 1, 37, 38, 0, 0, 39, 40],
        vec![1, 1, 40, 6, 0, 0, 0, 0],
        vec![99, 40],
        vec![29, 0, 0, 0, 0, 40],
        vec![1, 1, 33, 4, 40],
        vec![1, 0, 33, 4, 40],
        vec![1, 1, 33, 3, 40],
        vec![1, 0, 30, 6, 0, 0, 0, 40],
        vec![10, 0, 0, 40],
        vec![11, 0, 0, 40],
    ];
    codes.push([num.as_slice(), &[33, 4, 40]].concat());
    codes.push([num.as_slice(), zero.as_slice(), &[18, 40]].concat());
    for op in 15..=26 {
        codes.push([num.as_slice(), num.as_slice(), &[op, 40]].concat());
    }
    for b in codes {
        let mut p = plan.clone();
        let code = append(&mut p, &b);
        p.bindings.to_mut()[0].expr = code;
        mount(&p)
    }
}

// The native harness can also exercise the full derive and alias budgets
// without increasing the size of the Pilot's fixed vector reader.
// Save the real plan and exact Rust bytes. The wasm sweep uses these
// recordings even on hosts where the native K test linker is unavailable.
fn limit(
    k: &resolved_use::UseViews,
    node: &resolved_use::ResolvedNode,
    code: Code,
    alias: Option<(&str, Code)>,
    value: Option<Value>,
) {
    let mut arg = Vec::new();
    if let Some((name, c)) = alias {
        arg.extend([c.offset, c.len]);
        arg.extend(name.bytes().map(u32::from));
    }
    let bytes = value.map_or_else(Vec::new, |v| v.to_bytes());
    record(
        "limits.tsv",
        format!(
            "{:?}\t{:?}\t{:?}\t{}\t{}\t{arg:?}\t{bytes:?}",
            k.words, k.bytes, node.raw, code.offset, code.len
        ),
    );
}

pub fn limits() {
    std::fs::write("limits.tsv", "").unwrap();
    let p = compile_at_tier(include_str!("badge.contract"), ComponentTier::Defs).unwrap();
    let prop = p.component_defs[0].props.start;
    let call = Some(ComponentUsesId(0));
    let views = reference::resolved_use::UseViews::new(&p);
    let site = views.nodes().find(|n| n.use_id == call).unwrap().node;
    let mut cases = 0;
    for unsettled in [false, true] {
        for visible in [false, true] {
            for links in [62, 63, 64, 65, 319, 320, 321] {
                let mut p = p.clone();
                let mut body = derive(prop);
                body.push(40);
                for _ in 0..links {
                    let mut d = p.derives[prop as usize].clone();
                    d.owner = visible.then_some(p.component_defs[0].arm);
                    d.unsettled = unsettled;
                    d.body = append(&mut p, &body);
                    body = derive(p.derives.len() as u32);
                    body.push(40);
                    p.derives.push(d);
                }
                let code = append(&mut p, &body);
                let views = reference::resolved_use::UseViews::new(&p);
                let n = views.resolve(site, call).unwrap();
                let k = resolved_use::UseViews::new(&p);
                let node = k.resolve(site, call).unwrap();
                let want = n.argument_alias(code);
                assert_eq!(want.is_some(), links <= 320);
                assert_eq!(node.argument_alias(code), want);
                if visible {
                    assert_eq!(
                        n.literal_value(code).is_some(),
                        links < 64,
                        "prop at depth {links} unsettled {unsettled}"
                    );
                }
                assert_eq!(
                    node.literal_value(code),
                    n.literal_value(code),
                    "links {links} unsettled {unsettled}"
                );
                limit(&k, &node, code, want, n.literal_value(code));
                cases += 1;
            }
        }
        // End in a non-prop leaf. Every unsettled level then contributes
        // to the same frame depth, including the last one.
        let mut chain = p.clone();
        let mut body = vec![1, 1, 40];
        for depth in 1..=65 {
            let mut d = chain.derives[prop as usize].clone();
            d.owner = None;
            d.unsettled = unsettled;
            d.body = append(&mut chain, &body);
            body = derive(chain.derives.len() as u32);
            body.push(40);
            chain.derives.push(d);
            if depth < 63 {
                continue;
            }
            let code = append(&mut chain, &body);
            let views = reference::resolved_use::UseViews::new(&chain);
            let n = views.resolve(site, call).unwrap();
            let k = resolved_use::UseViews::new(&chain);
            let node = k.resolve(site, call).unwrap();
            let want = n.literal_value(code);
            assert_eq!(want.is_some(), depth <= 64);
            assert_eq!(node.literal_value(code), want);
            limit(&k, &node, code, n.argument_alias(code), want);
            cases += 1;
        }
        // A binary tree with sixteen levels charges 65,535 derives.
        let mut p = p.clone();
        let mut body = vec![1, 1, 40];
        let leaf = p.derives.len() as u32;
        for _ in 0..16 {
            let mut d = p.derives[prop as usize].clone();
            d.owner = None;
            d.unsettled = unsettled;
            d.body = append(&mut p, &body);
            let id = p.derives.len() as u32;
            p.derives.push(d);
            body = derive(id);
            body.push(36);
            body.extend(derive(id));
            body.push(40);
        }
        let mut root = derive(leaf + 15);
        for extra in 0..=2 {
            root.push(40);
            let code = append(&mut p, &root);
            let views = reference::resolved_use::UseViews::new(&p);
            let n = views.resolve(site, call).unwrap();
            let k = resolved_use::UseViews::new(&p);
            let node = k.resolve(site, call).unwrap();
            let want = n.literal_value(code);
            assert_eq!(want.is_some(), extra < 2);
            assert_eq!(
                node.literal_value(code),
                want,
                "extra {extra} unsettled {unsettled}"
            );
            limit(&k, &node, code, n.argument_alias(code), want);
            cases += 1;
            root.pop();
            root.push(36);
            root.extend(derive(leaf));
        }
    }
    println!("limits {cases} matched");
}

pub fn sites() {
    let path = std::env::current_dir().unwrap().join("badge.contract");
    let (plan, map) = reference::compile_path_mapped(&path).unwrap();
    let views = reference::resolved_use::UseViews::new(&plan);
    let packed = resolved_use::UseViews::new(&plan);
    let mut mounted = 0;
    for n in views.nodes() {
        let k = packed.resolve(n.node, n.use_id).unwrap();
        let site = n.use_source(&map);
        assert_eq!(site, k.use_source(&map));
        if site.is_some() {
            mounted += 1;
        }
    }
    assert!(mounted > 0, "expected a mapped call");
}
