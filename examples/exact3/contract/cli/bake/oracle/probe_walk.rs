pub fn probe_walk(r: &mut BakedSession, vp: (f32, f32)) {
    fn order(r: &BakedSession) {
        // Keep the recorded loan reproducible across Rust HashMap seeds.
        let mut ids = r.sites.keys().copied().collect::<Vec<_>>();
        ids.sort_unstable();
        let s = crate::walk_loan::forest(r, ids.into_iter());
        crate::vector(
            "preorder",
            &s,
            &r.preorder_ids()
                .into_iter()
                .flat_map(u32::to_le_bytes)
                .collect::<Vec<_>>(),
        );
    }
    order(r);
    let old = r.roots.clone();
    r.roots.push(u32::MAX - 1);
    order(r);
    let mut s = crate::walk_loan::requests(r, vp);
    for (i, id) in r.roots().into_iter().enumerate() {
        s[4..8].copy_from_slice(&(i as u32).to_le_bytes());
        let mut a = [0, id, vp.0.to_bits(), vp.1.to_bits()];
        crate::vector(
            "request",
            &s,
            &a.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>(),
        );
        if let Err(message) = r.compute_layout(id, vp.0, vp.1) {
            s[8] = 1;
            let site = r.site_of(id).map_or(!0, |x| x.0);
            a = [1, site, 0, 0];
            crate::vector(
                "request",
                &s,
                &a.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>(),
            );
            let mut input = vec![0; 16];
            input[..4].copy_from_slice(&site.to_le_bytes());
            input[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
            input.extend(message.as_bytes());
            if let Err(crate::BakeError::Lint { site, id, message }) =
                crate::bake_lint::lint_at(r, vp, true)
            {
                let mut answer = site.map_or(!0, |x| x.0).to_le_bytes().to_vec();
                answer.extend(id.as_bytes());
                answer.push(0);
                answer.extend(message.as_bytes());
                crate::vector("lint", &input, &answer);
            } else {
                panic!("unknown root accepted")
            }
            break;
        }
    }
    r.roots = old;
    let mut complete = crate::walk_loan::requests(r, vp);
    complete[4..8].copy_from_slice(&(r.roots.len() as u32).to_le_bytes());
    crate::vector("request", &complete, &[]);
}

// Hold the layout effect fixed while the original lint implementation
// consumes generated frame values. Record its request before returning.
pub fn generated_walk(r: &mut BakedSession, x: u32, y: u32, raw: bool) {
    let old = r.roots.clone();
    r.roots.push(x | 0x80000000);
    let s = crate::walk_loan::forest(r, r.sites.keys().copied());
    let a: Vec<_> = r
        .preorder_ids()
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
    crate::vector("preorder", &s, &a);
    r.roots = old;
    let vp = match if raw { 0 } else { x % 4 } {
        0 => (f32::from_bits(x), f32::from_bits(y)),
        1 => (f32::from_bits(0x3f000000 | (y & 0x7fffff)), -0.5),
        _ => ((x % 4096) as f32 + 0.5, (y % 8192) as f32 + 0.5),
    };
    r.frames.insert(
        2,
        Frame {
            x: 0.,
            y: 0.,
            width: f32::from_bits(x),
            height: f32::from_bits(y),
        },
    );
    let answered = x & 4 != 0;
    let mut trace = crate::sample_lint::Replay(r, vec![]);
    let result = crate::sample_lint::lint_at(&mut trace, vp, answered);
    let replies = trace.1;
    let mut s = crate::walk_loan::requests(r, vp);
    for (i, (root, w, h)) in replies.into_iter().enumerate() {
        s[4..8].copy_from_slice(&(i as u32).to_le_bytes());
        let d: Vec<_> = [0, root, w.to_bits(), h.to_bits()]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        crate::vector("request", &s, &d);
    }
    let mut answer = vec![];
    match result {
        Ok(()) => {}
        Err(crate::BakeError::Lint { site, id, message }) => {
            answer.extend(site.map_or(!0, |x| x.0).to_le_bytes());
            answer.extend(id.as_bytes());
            answer.push(0);
            answer.extend(message.as_bytes());
        }
        e => panic!("{e:?}"),
    }
    crate::vector("lint", &crate::lint_loan::pack(r, vp, answered), &answer);
}

// Exercise the Rust lint pass with measured frames lent by the probe.
// No layout rounding obscures the exact half-point boundaries.
pub fn lint_boundaries(r: &mut BakedSession) {
    use exact_kernel_style::{NodeType, PropId, PropValue, style_tree::StyleOp};
    for (kind, virtualized) in [
        (NodeType::ScrollView, None),
        (NodeType::List, None),
        (NodeType::List, Some(false)),
        (NodeType::List, Some(true)),
    ] {
        let mut ops = vec![
            StyleOp::CreateView {
                id: 1,
                node_type: kind,
            },
            StyleOp::CreateView {
                id: 2,
                node_type: NodeType::View,
            },
            StyleOp::SetChildren {
                id: 1,
                children: vec![2],
            },
            StyleOp::AttachRoot { id: 1 },
        ];
        if let Some(b) = virtualized {
            ops.push(StyleOp::SetProp {
                id: 1,
                prop: PropId::Virtualized,
                value: PropValue::Bool(b),
            });
        }
        r.tree = StyleTree::new();
        r.tree.apply(&ops).unwrap();
        r.roots = vec![1];
        r.frames.insert(
            2,
            Frame {
                y: 3.,
                height: 7.,
                ..Frame::default()
            },
        );
        let vp = (0.75, 0.6);
        for edge in [9.5f32, 10.5] {
            for bits in edge.to_bits() - 1..=edge.to_bits() + 1 {
                r.frames.insert(
                    1,
                    Frame {
                        height: f32::from_bits(bits),
                        ..Frame::default()
                    },
                );
                let mut trace = crate::sample_lint::Replay(r, vec![]);
                let got = crate::sample_lint::lint_at(&mut trace, vp, true);
                assert_eq!(trace.1, [(1, vp.0, vp.1)]);
                crate::lint_result(r, vp, true, got);
            }
        }
    }
    // Provide the post-layout frames directly. A NaN in the middle must
    // neither erase 100 nor allow the later 40 to become the maximum.
    r.tree = StyleTree::new();
    r.tree.apply(&[
        StyleOp::CreateView { id: 1, node_type: NodeType::ScrollView },
        StyleOp::CreateView { id: 2, node_type: NodeType::View },
        StyleOp::CreateView { id: 3, node_type: NodeType::View },
        StyleOp::CreateView { id: 4, node_type: NodeType::View },
        StyleOp::SetChildren { id: 1, children: vec![2, 3, 4] },
        StyleOp::AttachRoot { id: 1 },
    ]).unwrap();
    let vp = (320., 480.);
    for (middle, height, warn) in [(f32::NAN, 100., true), (f32::NAN, 40., false),
                                   (120., 100., false), (120., 120., true)] {
        for (id, h) in [(1, height), (2, 100.), (3, middle), (4, 40.)] {
            r.frames.insert(id, Frame { height: h, ..Frame::default() });
        }
        let mut trace = crate::sample_lint::Replay(r, vec![]);
        let got = crate::sample_lint::lint_at(&mut trace, vp, true);
        assert_eq!(matches!(got, Err(crate::BakeError::Lint { id: "bake-scroll-unbounded", .. })), warn);
        crate::lint_result(r, vp, true, got);
    }
    let missing = crate::lint_loan::pack_ids(r, vp, true, [99, 1, 2, 77, 3, 4, 55]);
    assert_eq!(missing, crate::lint_loan::pack(r, vp, true));
}

// A view ID is not a bound on the number of views in a projection.
pub fn sparse_views(r: &mut BakedSession) {
    use exact_kernel_style::{NodeType, style_tree::StyleOp};
    r.tree = StyleTree::new();
    r.sites.clear();
    let mut ops = vec![];
    for id in [42, 17, u32::MAX - 1] {
        ops.push(StyleOp::CreateView {
            id,
            node_type: NodeType::View,
        });
        r.sites.insert(id, NodesId(0));
    }
    ops.push(StyleOp::SetChildren {
        id: 42,
        children: vec![u32::MAX - 1, 17],
    });
    ops.push(StyleOp::AttachRoot { id: 42 });
    r.tree.apply(&ops).unwrap();
    r.roots = vec![42, 41];
    let input = crate::walk_loan::forest(r, [17,42,u32::MAX-1].into_iter());
    let expected: Vec<_> = r
        .preorder_ids()
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
    crate::vector("preorder", &input, &expected);
    let reversed = crate::walk_loan::forest(r, [u32::MAX-1,42,17].into_iter());
    crate::vector("preorder", &reversed, &expected);
}
