use super::*;
const MODES: [WritingMode; 5] = [
    WritingMode::HorizontalTb,
    WritingMode::VerticalRl,
    WritingMode::VerticalLr,
    WritingMode::SidewaysRl,
    WritingMode::SidewaysLr,
];
fn writing(mode: u32, dir: u32) -> Writing {
    Writing {
        mode: MODES[mode as usize],
        direction: if dir == 0 {
            Direction::Ltr
        } else {
            Direction::Rtl
        },
    }
}
pub fn sides(w: &[u32]) -> LayoutSides {
    LayoutSides {
        top: unit(w[0]),
        right: unit(w[1]),
        bottom: unit(w[2]),
        left: unit(w[3]),
    }
}
pub fn position(n: u32) -> Position {
    [
        Position::Static,
        Position::Relative,
        Position::Absolute,
        Position::Fixed,
        Position::Sticky,
    ][n as usize]
}
fn overflow(n: u32) -> Overflow {
    [
        Overflow::Visible,
        Overflow::Hidden,
        Overflow::Clip,
        Overflow::Scroll,
        Overflow::Auto,
    ][n as usize]
}

fn flow(v: &Words) -> OutOfFlow {
    use StaticAlignment::*;
    let align = [
        Near,
        Far,
        Center,
        SafeCenterNear,
        SafeCenterFar,
        SafeFar,
        SafeNear,
        SpaceCenter,
        SpaceEnd,
        SafeSpaceCenter,
        SafeSpaceEnd,
        SafeSpaceStart,
    ];
    OutOfFlow {
        node: NodeKey {
            index: v[28],
            generation: v[29],
        },
        static_position: LayoutPoint {
            x: unit(v[1]),
            y: unit(v[2]),
        },
        static_writing: writing(v[3], v[4]),
        static_rect: (v[5] != 0).then(|| StaticPositionRect {
            size: LayoutSize {
                width: unit(v[6]),
                height: unit(v[7]),
            },
            align: [align[v[8] as usize], align[v[9] as usize]],
        }),
        containing_block: (v[10] != 0).then(|| PositioningContainer {
            padding_box: rect(&v[11..]),
            writing: writing(v[15], v[16]),
        }),
    }
}

fn forwarded(c: &mut Cases, v: Words) {
    let mut tree = SimpleTree::default();
    let style = BoxStyle {
        position: position(v[21]),
        writing: writing(v[22], v[23]),
        overflow: [overflow(v[24]), overflow(v[25])],
        border: sides(&v[30..]),
        scrollbar_gutter: sides(&v[34..]),
        ..Default::default()
    };
    let parent = tree.insert(None, style);
    let child = tree.insert(
        Some(parent),
        BoxStyle {
            position: position(v[26]),
            ..Default::default()
        },
    );
    let mut f = flow(&v);
    f.node = child;
    let fragment = Fragment {
        node: parent,
        size: LayoutSize {
            width: unit(v[19]),
            height: unit(v[20]),
        },
        ..Default::default()
    };
    let result = f.forwarded(
        LayoutPoint {
            x: unit(v[17]),
            y: unit(v[18]),
        },
        &fragment,
        &tree,
    );
    assert_eq!(result.node, child);
    assert_eq!(result.static_rect, f.static_rect);
    assert_eq!(result.static_writing, f.static_writing);
    let mut answer = vec![
        result.static_position.x.raw() as u32,
        result.static_position.y.raw() as u32,
        result.containing_block.is_some() as u32,
    ];
    if let Some(cb) = result.containing_block {
        let r = cb.padding_box;
        answer.extend([
            r.x.raw() as u32,
            r.y.raw() as u32,
            r.width.raw() as u32,
            r.height.raw() as u32,
            cb.writing.mode as u32,
            cb.writing.direction as u32,
        ]);
    }
    c.check(v, &answer);
}

fn eval(c: &mut Cases, v: Words) {
    match v[0] {
        1 => measure(c, v),
        2 => {
            let k = NodeKey {
                index: v[1],
                generation: v[2],
            };
            let a = k.anonymous_text();
            let b = k.owner();
            c.check(
                v,
                &[
                    a.index,
                    a.generation,
                    k.is_anonymous_text() as u32,
                    b.index,
                    b.generation,
                ],
            );
        }
        3 => {
            let w = writing(v[1], v[2]);
            let [x, y] = w.reversed_physical_axes();
            c.check(
                v,
                &[
                    w.mode.is_vertical() as u32,
                    w.mode.is_unsupported() as u32,
                    x as u32,
                    y as u32,
                ],
            );
        }
        4 => {
            let h = SubtreeHints {
                node_flags: v[1] as u8,
                ..SubtreeHints::UNPROVEN
            };
            let d = SubtreeHints::UNPROVEN;
            c.check(
                v,
                &[
                    h.node_no_own_inline_basis() as u32,
                    h.node_fixed_px_inline() as u32,
                    d.unproven_natural_height as u32,
                    d.intrinsic_depends_on_block as u32,
                    d.node_flags as u32,
                    BreakRules::COLUMN.0,
                    BreakRules::COLUMN_CONTENT.0,
                ],
            );
        }
        5 => {
            let b = Baselines {
                first: (v[1] != 0).then_some(unit(v[2])),
                last: (v[3] != 0).then_some(unit(v[4])),
            };
            let a = b.for_alignment(v[5] != 0);
            let h = b.horizontal(
                MODES[v[6] as usize],
                MODES[v[7] as usize],
                unit(v[8]),
                v[5] != 0,
            );
            c.check(
                v,
                &[
                    a.is_some() as u32,
                    a.unwrap_or_default().raw() as u32,
                    h.raw() as u32,
                ],
            );
        }
        6 => {
            let mut b = Budget::new(v[1]);
            let initial = [b.remaining, b.spent];
            b.spent = v[2];
            let mut answer = Vec::new();
            for n in &v[3..6] {
                answer.extend([b.charge(*n) as u32, b.remaining, b.spent]);
            }
            answer.extend(initial);
            c.check(v, &answer);
        }
        7 => {
            let r = AspectRatio::new(f32::from_bits(v[2]), f32::from_bits(v[3]));
            match AspectRatio::preferred((v[1] != 0).then_some(r)) {
                Ok(None) => c.check(v, &[0]),
                Ok(Some(ratio)) => {
                    assert_eq!(ratio, r);
                    c.check(
                        v,
                        &[
                            1,
                            v[2],
                            v[3],
                            ratio.transfer(unit(v[4]), v[5] != 0).raw() as u32,
                        ],
                    );
                }
                Err(UnitDiagnostic::NanInput) => c.check(v, &[2]),
                Err(UnitDiagnostic::Saturated) => c.check(v, &[3]),
                other => panic!("{other:?}"),
            }
        }
        10 => {
            let f = flow(&v);
            let axis = v[17] as usize;
            let cb = PositioningContainer {
                padding_box: rect(&v[11..]),
                writing: writing(v[15], v[16]),
            };
            let offer = f.static_offer(axis, unit(v[19]), unit(v[20]));
            let offset = f.static_offset(axis, unit(v[18]), sides(&v[21..]), cb);
            c.check(v, &[offer.raw() as u32, offset.raw() as u32]);
        }
        11 => forwarded(c, v),
        17 => {
            let m = LeafMetrics::fixed([unit(v[1]), unit(v[2])]);
            let mut answer = vec![
                m.size[0].raw() as u32,
                m.size[1].raw() as u32,
                m.has_natural_size as u32,
            ];
            for x in m.contributions {
                answer.extend([x.min_content.raw() as u32, x.max_content.raw() as u32]);
            }
            answer.extend([m.ratio.is_some() as u32, m.baseline.is_some() as u32]);
            c.check(v, &answer);
        }
        _ => panic!("unrecognized input {v:?}"),
    }
}

pub fn harvested(c: &mut Cases, path: String) {
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let words: Vec<u32> = line
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        // Private methods cannot be called by another crate. Strip their recorded
        // answer before passing inputs to K, including the 64-word deps trace.
        let n = match words[0] {
            8 => 49,
            9 => 16,
            13 => 11,
            16 => 14,
            _ => words.len(),
        };
        let mut v = [0; 64];
        v[..n].copy_from_slice(&words[..n]);
        if n < words.len() {
            c.check(v, &words[n..]);
        } else {
            eval(c, v);
        }
    }
}

pub fn generated(c: &mut Cases, rng: &mut Random) {
    for i in 0..256 {
        let mut v = [0; 64];
        v[..3].copy_from_slice(&[2, rng.coordinate(), rng.coordinate()]);
        eval(c, v);
        v.fill(0);
        v[..3].copy_from_slice(&[3, i % 5, (i / 5) % 2]);
        eval(c, v);
        v.fill(0);
        v[..2].copy_from_slice(&[4, i]);
        eval(c, v);
        v[..9].copy_from_slice(&[
            5,
            i & 1,
            rng.coordinate(),
            (i >> 1) & 1,
            rng.coordinate(),
            (i >> 2) & 1,
            (i / 8) % 5,
            (i / 40) % 5,
            rng.coordinate(),
        ]);
        eval(c, v);
        v.fill(0);
        v[..6].copy_from_slice(&[
            6,
            rng.coordinate(),
            rng.coordinate(),
            rng.coordinate(),
            1,
            0,
        ]);
        eval(c, v);
    }
    let bits = [
        0, 0x80000000, 1, 2, 0x007fffff, 0x00800000, 0x00001000, 0x3f800000, 0x3f7fffff,
        0x3f800001, 0x40000000, 0x7f7fffff, 0x7f800000, 0xff800000, 0x7fc00000, 0xff800001,
        0xbf800000,
    ];
    for a in bits {
        for b in bits {
            for raw in [0, 1, u32::MAX, i32::MIN as u32, i32::MAX as u32] {
                let mut v = [0; 64];
                v[..6].copy_from_slice(&[7, 1, a, b, raw, rng.next() & 1]);
                eval(c, v);
            }
        }
    }
    for i in 0..2048 {
        let mut v = [0; 64];
        v.fill(0);
        v[..6].copy_from_slice(&[
            7,
            (i != 0) as u32,
            rng.next() >> 1,
            rng.next() >> 1,
            rng.coordinate(),
            i & 1,
        ]);
        eval(c, v);
    }
    for i in 0..2400 {
        let mut v = [0; 64];
        for word in &mut v[1..38] {
            *word = rng.coordinate();
        }
        if i % 2 == 0 {
            for word in &mut v[1..38] {
                *word = (rng.next() % 4001).wrapping_sub(1000);
            }
        }
        v[0] = 10;
        v[30..].fill(0);
        v[3] = rng.next() % 5;
        v[4] = rng.next() & 1;
        v[5] = (i % 13 != 0) as u32;
        v[8] = (i / 2) % 12;
        v[9] = (i / 2 + 5) % 12;
        v[10] = 0;
        v[15] = rng.next() % 5;
        v[16] = rng.next() & 1;
        v[17] = (i / 24) % 2;
        eval(c, v);
        if i < 480 {
            v[0] = 11;
            for word in &mut v[30..38] {
                *word = rng.coordinate();
            }
            v[10] = (i % 3 == 0) as u32;
            v[17] = rng.coordinate();
            v[21] = i % 5;
            v[22] = (i / 5) % 5;
            v[23] = rng.next() & 1;
            v[24] = rng.next() % 5;
            v[25] = rng.next() % 5;
            v[26] = (i / 25) % 5;
            eval(c, v);
        }
    }
}
