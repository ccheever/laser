use graph_k as k;
type U = LayoutUnit;

fn pair(hi: u32, lo: u32) -> u64 {
    u64::from(hi) << 32 | u64::from(lo)
}
fn key(n: NodeKey) -> u64 {
    pair(n.generation, n.index)
}
fn xy(x: U, y: U) -> u64 {
    pair(x.raw() as u32, y.raw() as u32)
}
fn hi(w: u64) -> i32 {
    (w >> 32) as i32
}
fn lo(w: u64) -> i32 {
    w as i32
}
fn opt(id: Option<u32>) -> u64 {
    id.map_or(0, |v| pair(1, v))
}
fn unit(v: Option<U>) -> u64 {
    opt(v.map(|n| n.raw() as u32))
}
fn optional(w: u64) -> Option<U> {
    (w >> 32 != 0).then(|| U::from_raw(lo(w)))
}
fn rect(a: u64, b: u64) -> LayoutRect {
    LayoutRect {
        x: U::from_raw(hi(a)),
        y: U::from_raw(lo(a)),
        width: U::from_raw(hi(b)),
        height: U::from_raw(lo(b)),
    }
}
fn proof(tag: u64) -> HeightProof {
    match tag {
        0 => HeightProof::Definite,
        1 => HeightProof::Measured,
        2 => HeightProof::Unproved,
        _ => unreachable!(),
    }
}
fn span_len(n: usize) -> u32 {
    u32::try_from(n).expect("graph length out of range")
}
fn check_fragment(f: &Fragment) {
    match k::la_graph_payload_status(
        f.scroll.is_some(),
        f.baselines.first.is_some() || f.baselines.last.is_some(),
        f.size.height.raw(),
        f.children.len() as u64,
        f.out_of_flow.len() as u64,
    )
    .unwrap()
    {
        1 => (),
        2 => panic!("assertion failed: min <= max"),
        3 => panic!("child list length out of range"),
        4 => panic!("out of flow length out of range"),
        _ => unreachable!(),
    }
}
fn encode(f: &Fragment, directory: u32) -> [u64; 26] {
    let (port, overflow) = f
        .scroll
        .as_ref()
        .map(|s| (s.port, s.overflow))
        .unwrap_or_default();
    [
        key(f.node),
        pair(f.index, f.key.0.0),
        f.key.1.0,
        xy(f.size.width, f.size.height),
        pair(directory, f.children.len().try_into().unwrap()),
        opt(f.lines.map(|id| id.0)),
        xy(f.overflow.x, f.overflow.y),
        xy(f.overflow.width, f.overflow.height),
        f.scroll.is_some() as u64,
        xy(port.x, port.y),
        xy(port.width, port.height),
        xy(overflow.x, overflow.y),
        xy(overflow.width, overflow.height),
        unit(f.baselines.first),
        unit(f.baselines.last),
        xy(f.padding.top, f.padding.right),
        xy(f.padding.bottom, f.padding.left),
        xy(f.border.top, f.border.right),
        xy(f.border.bottom, f.border.left),
        unit(f.bfc_block_offset),
        xy(f.end_margin_strut.positive, f.end_margin_strut.negative),
        opt(f.exclusions_out.map(|id| id.0)),
        opt(f.break_token.map(|id| id.0)),
        u64::from(span_len(f.out_of_flow.len())),
        pair(
            f.proof as u32,
            (f.self_collapsing as u32) << 1 | f.provisional.is_some() as u32,
        ),
        f.provisional.unwrap_or_default().0,
    ]
}
fn intrinsic_words(i: IntrinsicInput) -> [u64; 7] {
    [
        i.epoch.0,
        i.env.0,
        pair(i.writing.mode as u32, i.writing.direction as u32),
        unit(i.percent_basis[0]),
        unit(i.percent_basis[1]),
        unit(i.definite_block),
        i.ignore_preferred_inline_size as u64 | (i.ignore_inline_bounds as u64) << 1,
    ]
}
fn values(src: &[u64]) -> [u64; 7] {
    let mut dst = [0; 7];
    assert_eq!(k::la_graph_values(src, &mut dst).unwrap(), 1);
    dst
}
fn memo(epoch: Epoch, env: EnvRevision) -> LeafMemo {
    let d = values(&[1, epoch.0, env.0]);
    LeafMemo {
        epoch: Epoch(d[0]),
        env: EnvRevision(d[1]),
        min_w: hi(d[2]),
        max_w: lo(d[2]),
        nat_h: hi(d[3]),
        nat_baseline: lo(d[3]),
        nat_block_cap: hi(d[4]),
        last_w: lo(d[4]),
        last_h: hi(d[5]),
        last_baseline: lo(d[5]),
        last_block_cap: lo(d[6]),
    }
}
fn overflow(f: &Fragment, s: &crate::BoxStyle) -> LayoutRect {
    let d = values(&[
        2,
        xy(f.size.width, f.size.height),
        xy(f.overflow.x, f.overflow.y),
        xy(f.overflow.width, f.overflow.height),
        s.writing.mode as u64,
        pair(s.overflow[0] as u32, s.overflow[1] as u32),
    ]);
    rect(d[0], d[1])
}
fn normalize(
    i: IntrinsicInput,
    solver: crate::Solver,
    d: &SubtreeDeps,
    h: SubtreeHints,
    s: &crate::BoxStyle,
    leaf: bool,
) -> IntrinsicInput {
    let mut a = [0; 22];
    a[0] = 3;
    a[1..8].copy_from_slice(&intrinsic_words(i));
    a[8..].copy_from_slice(&[
        solver as u64,
        d.percentage[0] as u64,
        d.percentage[1] as u64,
        d.calc[0] as u64,
        d.calc[1] as u64,
        d.available_block as u64,
        h.intrinsic_depends_on_block as u64,
        h.node_flags as u64,
        (s.leaf_sizing == crate::LeafSizing::Intrinsic) as u64,
        (s.size[0] == crate::LengthValue::Auto) as u64,
        (s.min_size[0] == crate::LengthValue::Auto) as u64,
        (s.max_size[0] == crate::LengthValue::Auto) as u64,
        s.aspect_ratio.is_some() as u64,
        leaf as u64,
    ]);
    let v = values(&a);
    IntrinsicInput {
        percent_basis: [optional(v[3]), optional(v[4])],
        definite_block: optional(v[5]),
        ignore_preferred_inline_size: v[6] & 1 != 0,
        ignore_inline_bounds: v[6] & 2 != 0,
        ..i
    }
}
fn normalize_space(
    v: &ConstraintSpace,
    deps: &SubtreeDeps,
    hints: SubtreeHints,
) -> ConstraintSpace {
    let a = space_wire::encode(v, deps, hints);
    let mut dst = [0; 37];
    assert!(k::la_graph_normalize_space(&a, &mut dst).unwrap());
    space_wire::unpack(&dst)
}

fn sides(a: u64, b: u64) -> LayoutSides {
    LayoutSides {
        top: U::from_raw(hi(a)),
        right: U::from_raw(lo(a)),
        bottom: U::from_raw(hi(b)),
        left: U::from_raw(lo(b)),
    }
}
fn decode(row: &[u64; 26], children: ChildList, out_of_flow: Box<[OutOfFlow]>) -> Fragment {
    assert_eq!(children.len(), row[4] as u32 as usize);
    assert_eq!(out_of_flow.len(), row[23] as u32 as usize);
    let id = |w: u64| (w >> 32 != 0).then_some(w as u32);
    Fragment {
        node: NodeKey {
            index: row[0] as u32,
            generation: (row[0] >> 32) as u32,
        },
        index: (row[1] >> 32) as u32,
        key: (SpaceId(row[1] as u32), Epoch(row[2])),
        size: LayoutSize {
            width: U::from_raw(hi(row[3])),
            height: U::from_raw(lo(row[3])),
        },
        children,
        lines: id(row[5]).map(LinesId),
        overflow: rect(row[6], row[7]),
        scroll: (row[8] != 0).then(|| {
            Box::new(crate::ScrollGeometry {
                port: rect(row[9], row[10]),
                overflow: rect(row[11], row[12]),
            })
        }),
        baselines: Baselines {
            first: optional(row[13]),
            last: optional(row[14]),
        },
        padding: sides(row[15], row[16]),
        border: sides(row[17], row[18]),
        bfc_block_offset: optional(row[19]),
        self_collapsing: row[24] & 2 != 0,
        end_margin_strut: MarginStrut {
            positive: U::from_raw(hi(row[20])),
            negative: U::from_raw(lo(row[20])),
        },
        exclusions_out: id(row[21]).map(ExclusionSpaceId),
        break_token: id(row[22]).map(BreakTokenId),
        out_of_flow,
        proof: proof(row[24] >> 32),
        provisional: (row[24] & 1 != 0).then_some(EstimateRevision(row[25])),
    }
}
