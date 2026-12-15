use crate::*;

pub fn pack(v: &ConstraintSpace) -> [u64; 35] {
    let mut a = [0; 35];
    for i in 0..2 {
        match v.available[i] {
            Available::Definite(u) => a[2 * i + 1] = raw(u),
            Available::MinContent => a[2 * i] = 1,
            Available::MaxContent => a[2 * i] = 2,
        }
        if let Some((u, d)) = v.fixed[i] {
            a[4 + i * 3] = 1;
            a[5 + i * 3] = raw(u);
            a[6 + i * 3] = d.0 as u64;
        }
        if let Some(u) = v.percent_basis[i] {
            a[10 + i * 2] = 1;
            a[11 + i * 2] = raw(u);
        }
        a[14 + i] = v.ignore_own_size[i] as u64;
        a[16 + i] = v.ignore_own_bounds[i] as u64;
    }
    a[18] = v.layout_root as u64;
    a[19] = v.new_formatting_context as u64;
    a[20] = raw(v.margin_strut.positive);
    a[21] = raw(v.margin_strut.negative);
    if let Some(p) = v.bfc_offset {
        a[22] = 1;
        a[23] = raw(p.x);
        a[24] = raw(p.y);
    }
    if let Some(u) = v.clearance_floor {
        a[25] = 1;
        a[26] = raw(u);
    }
    if let Some(e) = v.exclusions {
        a[27] = 1;
        a[28] = e.0.into();
    }
    if let Some(f) = v.fragmentainer {
        a[29] = 1;
        a[30] = raw(f.available_block);
        a[31] = f.break_rules.0.into();
    }
    if let Some(t) = v.incoming_break {
        a[32] = 1;
        a[33] = t.0.into();
    }
    a[34] = v.env.0;
    a
}
fn raw(u: LayoutUnit) -> u64 {
    u.raw() as u32 as u64
}
pub fn encode(v: &ConstraintSpace, d: &SubtreeDeps, h: SubtreeHints) -> Vec<u64> {
    let mut a = pack(v).to_vec();
    a.extend([
        v.writing.mode as u64,
        v.writing.direction as u64,
        d.percentage[0],
        d.percentage[1],
        d.calc[0],
        d.calc[1],
        d.available_block,
        d.clearance,
        h.node_flags as u64,
    ]);
    a
}
pub fn unpack(a: &[u64]) -> ConstraintSpace {
    use WritingMode::*;
    let u = |i: usize| LayoutUnit::from_raw(a[i] as i32);
    let opt = |i: usize| (a[i] != 0).then(|| u(i + 1));
    let fix = |i: usize| opt(i).map(|x| (x, Definite(a[i + 2] != 0)));
    ConstraintSpace {
        available: [0, 2].map(|i| match a[i] {
            0 => Available::Definite(u(i + 1)),
            1 => Available::MinContent,
            _ => Available::MaxContent,
        }),
        fixed: [fix(4), fix(7)],
        percent_basis: [opt(10), opt(12)],
        ignore_own_size: [a[14] != 0, a[15] != 0],
        ignore_own_bounds: [a[16] != 0, a[17] != 0],
        layout_root: a[18] != 0,
        new_formatting_context: a[19] != 0,
        margin_strut: MarginStrut {
            positive: u(20),
            negative: u(21),
        },
        bfc_offset: (a[22] != 0).then(|| LayoutPoint { x: u(23), y: u(24) }),
        clearance_floor: opt(25),
        exclusions: (a[27] != 0).then(|| ExclusionSpaceId(a[28] as u32)),
        fragmentainer: (a[29] != 0).then(|| Fragmentainer {
            available_block: u(30),
            break_rules: BreakRules(a[31] as u32),
        }),
        incoming_break: (a[32] != 0).then(|| BreakTokenId(a[33] as u32)),
        env: EnvRevision(a[34]),
        writing: Writing {
            mode: [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][a[35] as usize],
            direction: [Direction::Ltr, Direction::Rtl][a[36] as usize],
        },
    }
}
