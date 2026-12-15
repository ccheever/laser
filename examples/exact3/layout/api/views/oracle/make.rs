use exact_layout::*;
use std::io::Write;
#[allow(dead_code)]
#[path = "adapter/wire.rs"]
mod wire;
use wire::*;

fn writing(mode: u32, dir: u32) -> Writing {
    use WritingMode::*;
    Writing {
        mode: [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][mode as usize],
        direction: [Direction::Ltr, Direction::Rtl][dir as usize],
    }
}
fn sizing(v: u32) -> BoxSizing {
    [BoxSizing::ContentBox, BoxSizing::BorderBox][v as usize]
}
fn style(s: &[u32]) -> BoxStyle {
    BoxStyle {
        overflow: [overflow(s[1]), overflow(s[2])],
        writing: writing(s[3], 0),
        box_sizing: sizing(s[4]),
        aspect_ratio_content_box: s[5] != 0,
        border: unsides(&s[6..]),
        scrollbar_gutter: unsides(&s[10..]),
        ..Default::default()
    }
}
fn size(s: &[u32]) -> LayoutSize {
    LayoutSize {
        width: unit(s[0]),
        height: unit(s[1]),
    }
}

#[derive(Default)]
struct Cases {
    c: ScrollContent,
    bytes: Vec<u8>,
}
impl Cases {
    fn case(&mut self, s: &[u32]) {
        let c = &mut self.c;
        let mut d = Vec::new();
        let mut scalar = |u| d.push(raw(u));
        match s[0] {
            1 => d.extend(
                Overflow::computed_pair([overflow(s[1]), overflow(s[2])]).map(|v| v as u32),
            ),
            2 => d.push(overflow(s[1]).is_scrollable() as u32),
            3 => scalar(sizing(s[1]).border_size(unit(s[2]), unit(s[3]))),
            4 => d.push(style(s).is_scroll_container() as u32),
            5 => d.extend(sides(style(s).padding_edge_inset())),
            6 => scalar(style(s).gutter_extent(s[14] as usize)),
            7 => scalar(style(s).specified_border_size(unit(s[14]), s[15] as usize, unit(s[16]))),
            8 => scalar(style(s).transfer_sized(
                AspectRatio::new(f32::from_bits(s[14]), f32::from_bits(s[15])),
                unit(s[16]),
                s[17] as usize,
                [unit(s[18]), unit(s[19])],
            )),
            9 => d.extend(rect(style(s).scrollport(size(&s[14..])))),
            10 => d.extend(rect(
                ScrollGeometry {
                    port: unrect(&s[1..]),
                    overflow: unrect(&s[5..]),
                }
                .border_overflow(size(&s[9..])),
            )),
            11 => d.push(has_scrollable_area(unrect(&s[1..])) as u32),
            12 => *c = ScrollContent::default(),
            13 => d.push(c.visits()),
            14 => match std::panic::catch_unwind(|| c.border_overflow(size(&s[1..]))) {
                Ok(r) => d.extend(rect(r)),
                Err(_) => d.push(u32::MAX),
            },
            15 => {
                if let Ok(g) = std::panic::catch_unwind(|| {
                    c.finish(&style(s), size(&s[14..]), [s[16] != 0, s[17] != 0])
                }) {
                    d.push(g.is_some() as u32);
                    if let Some(g) = g {
                        d.extend(rect(g.port));
                        d.extend(rect(g.overflow));
                    }
                } else {
                    d.push(u32::MAX);
                }
            }
            16 => {
                c.include_block_flow_end(LayoutSum::from_raw((s[1] as i64) | ((s[2] as i64) << 32)))
            }
            17 => c.shift_block(unit(s[1])),
            18..=21 => {
                let p = LayoutPoint {
                    x: unit(s[1]),
                    y: unit(s[2]),
                };
                let rev = [s[3] != 0, s[4] != 0];
                match s[0] {
                    18 => c.include(unrect(&s[3..]), p),
                    19 => {
                        c.include_flow(p, size(&s[5..]), unsides(&s[7..]), unsides(&s[11..]), rev)
                    }
                    20 => c.include_in_flow(unrect(&s[7..]), p, unrect(&s[11..]), rev),
                    _ => c.include_positioned(
                        unrect(&s[7..]),
                        p,
                        size(&s[5..]),
                        unrect(&s[11..]),
                        rev,
                    ),
                }
            }
            22 => {
                let edges = |i: usize| std::array::from_fn(|j| unit(s[i + j]));
                let r = StickyConstraint {
                    root: NodeKey::default(),
                    epoch: Epoch(0),
                    scroller: None,
                    natural: edges(5),
                    limits: edges(9),
                    port: edges(13),
                    insets: std::array::from_fn(|j| {
                        (s[17 + 2 * j] != 0).then(|| unit(s[18 + 2 * j]))
                    }),
                    writing: writing(s[3], s[4]),
                };
                let p = r.offset(LayoutPoint {
                    x: unit(s[1]),
                    y: unit(s[2]),
                });
                d.extend([raw(p.x), raw(p.y)]);
            }
            _ => panic!("{s:?}"),
        }
        let header = s.len() as u32 | ((d.len() as u32) << 8);
        for v in std::iter::once(header).chain(s.iter().copied()).chain(d) {
            self.bytes.extend(v.to_le_bytes());
        }
    }
    fn check(&mut self, st: &BoxStyle, rev: [u32; 2]) {
        self.case(&[13]);
        self.case(&[14, 101, 103]);
        self.case(&styled(15, st, &[101, 103, rev[0], rev[1]])[..18]);
    }
}
fn main() {
    let mut cases = Cases::default();
    cases.case(&[12]);
    for line in std::io::stdin().lines() {
        let row: Vec<_> = line
            .unwrap()
            .split_whitespace()
            .map(|x| x.parse::<u32>().unwrap())
            .collect();
        if row[0] != 23 {
            cases.case(&row);
        }
    }
    for a in 0..5 {
        cases.case(&[2, a]);
        for b in 0..5 {
            cases.case(&[1, a, b]);
        }
    }
    let mut seed = 0x5ca11234u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for k in 0..96u32 {
        let rev = [k & 1, (k >> 1) & 1];
        let mut num = || {
            let v = next();
            match k % 4 {
                0 => v,
                1 => v % 80,
                2 => (v % 100).wrapping_sub(29),
                _ => [0, 1, u32::MAX, 0x80000000, 0x7fffffff][(v % 5) as usize],
            }
        };
        let a: [u32; 20] = std::array::from_fn(|_| num());
        let b = BoxStyle {
            writing: writing(k % 5, 0),
            box_sizing: sizing((k >> 2) & 1),
            overflow: [overflow(k % 5), overflow((k / 5) % 5)],
            aspect_ratio_content_box: k & 8 != 0,
            border: unsides(&a),
            scrollbar_gutter: unsides(&a[4..]),
            ..Default::default()
        };
        cases.case(&[3, b.box_sizing as u32, a[8], a[9]]);
        for (op, extra) in [
            (4, vec![]),
            (5, vec![]),
            (6, vec![k & 1]),
            (7, vec![a[8], k & 1, a[9]]),
            (
                8,
                vec![3f32.to_bits(), 2f32.to_bits(), a[8], k & 1, a[9], a[10]],
            ),
            (9, vec![a[8], a[9]]),
        ] {
            cases.case(&styled(op, &b, &extra)[..14 + extra.len()]);
        }
        cases.case(&[
            10, a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9],
        ]);
        cases.case(&[11, a[0], a[1], a[2], a[3]]);
        cases.case(&[12]);
        for op in [20, 21, 18, 19, 16, 17] {
            match op {
                16 => cases.case(&[16, a[3], a[4] & 0x7fffffff]),
                17 => cases.case(&[17, a[10]]),
                18 => cases.case(&[18, a[3], a[4], a[0], a[1], a[5], a[6]]),
                _ => cases.case(&[
                    op, a[0], a[1], rev[0], rev[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9],
                    a[10], a[11],
                ]),
            }
            cases.check(&b, rev);
        }
        let mut arg = vec![22, a[0], a[1], k % 5, k & 1];
        arg.extend(&a[2..14]);
        for i in 0..4 {
            arg.extend([(k >> i) & 1, a[14 + i]]);
        }
        cases.case(&arg);
    }
    let scroll = BoxStyle {
        overflow: [Overflow::Auto; 2],
        ..Default::default()
    };
    for op in [20, 21] {
        for axis in 0..2 {
            for reverse in [0, 1] {
                for delta in [-1, 0, 1] {
                    let mut row = [op, 10, 10, 0, 0, 5, 5, 0, 0, 5, 5, 0, 0, 40, 40];
                    row[1 + axis] = ((if reverse == 1 { 40 } else { -5 }) + delta) as u32;
                    row[3 + axis] = reverse;
                    // Keep the opposite edge observable even when the tested
                    // edge lies inside the eventual border and port.
                    row[2 - axis] = 250;
                    cases.case(&[12]);
                    cases.case(&row);
                    cases.check(&scroll, [reverse, reverse]);
                    row[5] = 0;
                    row[7] = 30;
                    row[8] = 30;
                    cases.case(&[12]);
                    cases.case(&row);
                    cases.check(&scroll, [0, 0]);
                }
            }
        }
    }
    for (width, height) in [(0, 5), (5, 0), (5, 5)] {
        cases.case(&[12]);
        cases.case(&[
            21,
            (-40i32) as u32,
            250,
            0,
            0,
            width,
            height,
            50,
            0,
            5,
            5,
            0,
            0,
            40,
            40,
        ]);
        cases.check(&scroll, [0, 0]);
    }
    for end in [i64::MAX, i64::MIN, 0, 1, -1] {
        cases.case(&[12]);
        cases.case(&[16, end as u32, (end >> 32) as u32]);
        cases.case(&[17, 1]);
        cases.check(&scroll, [0, 0]);
    }
    for span in [0, 1] {
        cases.case(&[12]);
        cases.case(&[16, 300, 0]);
        cases.case(&styled(15, &scroll, &[span, 10, 0, 0])[..18]);
        cases.case(&[17, u32::MAX]);
        cases.check(&scroll, [0, 0]);
    }
    std::io::stdout().write_all(&cases.bytes).unwrap();
}
