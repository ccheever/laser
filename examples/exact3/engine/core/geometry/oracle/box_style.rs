//! BoxStyle's style through the public surface (box_style.bin): declaration
//! sequences applied to a parent and a child box, then what each box answers
//! (sized_image, viewport_with_zero_minima) and what the four admission passes
//! report of the pair; and inspected boxes, with the border grid gap and a
//! metadata box's display. K replays the same words through its row.
use exact_core::{
    layout_seam::eligibility::*,
    style_ir::{Align, Display, FlexDirection, StylePropId as P, StyleValue as V},
};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.next() as usize % items.len()]
    }
}

fn words(v: V) -> [u32; 4] {
    match v {
        V::Length(a) => [1, a as u32, 0, 0],
        V::Percent(a) => [2, a as u32, 0, 0],
        V::Auto => [3, 0, 0, 0],
        V::Color(a) => [4, a, 0, 0],
        V::Display(a) => [5, a as u32, 0, 0],
        V::FlexDirection(a) => [6, a as u32, 0, 0],
        V::Align(a) => [7, a as u32, 0, 0],
        V::Keyword(a) => [12, a.into(), 0, 0],
        V::Factor(a) => [13, a, 0, 0],
        V::ColorPair([a, b]) => [19, a, b, 0],
        V::MathPx(a, b) => {
            let n = u64::from_le_bytes(b);
            [31, a.into(), n as u32, (n >> 32) as u32]
        }
        V::Hairline => [32, 0, 0, 0],
        _ => unreachable!(),
    }
}

const FACTORS: [f32; 8] = [0., -0., 1.5, -1., f32::NAN, f32::INFINITY, 3.4e7, 0.333];

fn corpus() -> Vec<V> {
    let mut all = vec![
        V::Length(0), V::Length(64), V::Length(-64), V::Length(i32::MIN),
        V::Percent(10_000), V::Percent(5_000), V::Auto, V::Color(0x112233ff),
        V::Display(Display::Block), V::Display(Display::Flex), V::Display(Display::None), V::Display(Display::Grid),
        V::FlexDirection(FlexDirection::Column), V::Align(Align::Center), V::Align(Align::Baseline),
        V::Keyword(0), V::Keyword(1), V::Keyword(2), V::Keyword(3), V::Keyword(258),
        V::Hairline, V::ColorPair([1, 2]), V::MathPx(3, [1, 2, 3, 4, 5, 6, 7, 8]),
    ];
    all.extend(FACTORS.map(|f| V::Factor(f.to_bits())));
    all
}

/// A value for p: half the time one of its own kind, otherwise any.
fn value(r: &mut Rng, p: u16, all: &[V]) -> V {
    if r.next() % 2 == 0 {
        return r.pick(all);
    }
    match p {
        6 => V::Display(r.pick(&[Display::Block, Display::Flex, Display::None, Display::Grid])),
        7 => V::FlexDirection(r.pick(&[FlexDirection::Row, FlexDirection::Column])),
        8 => V::Align(r.pick(&[Align::Start, Align::Stretch, Align::Baseline])),
        12 | 14 | 23 | 26 | 27 | 40..=46 => V::Keyword(r.pick(&[0, 1, 2, 3, 258])),
        13 | 47 | 36..=39 => {
            if r.next() % 5 == 0 {
                V::Hairline
            } else {
                V::Factor(r.pick(&FACTORS).to_bits())
            }
        }
        _ => r.pick(&[V::Length(0), V::Length(64), V::Percent(10_000), V::Auto]),
    }
}

const BOXES: [u16; 30] = [
    1, 2, 6, 9, 10, 12, 14, 19, 22, 23, 24, 25, 28, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 47, 48, 52,
];

fn declarations(r: &mut Rng, all: &[V]) -> Vec<(P, V)> {
    let mut out = vec![];
    if r.next() % 3 == 0 {
        out.push((P::WIDTH, V::Percent(10_000)));
        out.push((P::HEIGHT, V::Percent(10_000)));
    }
    for _ in 0..r.next() % 6 {
        let p = if r.next() % 4 == 0 { 1 + (r.next() % 70) as u16 } else { r.pick(&BOXES) };
        out.push((P(p), value(r, p, all)));
    }
    out
}

fn put(data: &mut Vec<u8>, declared: &[(P, V)]) {
    data.push(declared.len() as u8);
    for &(p, v) in declared {
        data.extend(u32::from(p.0).to_le_bytes());
        for w in words(v) {
            data.extend(w.to_le_bytes());
        }
    }
}

fn pairs(data: &mut Vec<u8>, r: &mut Rng, all: &[V]) {
    let cases = 1500u32;
    data.extend(cases.to_le_bytes());
    for _ in 0..cases {
        let mut boxes = [BoxStyle::default(), BoxStyle::default()];
        for b in &mut boxes {
            let declared = declarations(r, all);
            for &(p, v) in &declared {
                b.apply(p, v);
            }
            b.text = r.next() % 4 == 0;
            b.fixed_border_colours = (r.next() % 16) as u8;
            put(data, &declared);
            data.push(b.text as u8 | b.fixed_border_colours << 4);
        }
        let columns = r.pick(&[0usize, 1, 4096, 4097]);
        data.extend((columns as u32).to_le_bytes());
        for b in &boxes {
            data.extend([b.sized_image() as u8, b.viewport_with_zero_minima() as u8]);
        }
        let parent = |i: usize| (i == 1).then_some(0);
        let mut keys = vec![];
        solver_gaps(&boxes, parent, |_| Some(columns), |k| {
            keys.push(match k {
                "layout.positioned-percent-block-offset" => 1,
                "layout.positioned-block-alignment" => 2,
                "layout.grid-track-limit" => 3,
                _ => unreachable!(),
            })
        });
        data.push(keys.len() as u8);
        data.extend(keys);
        let mut paint = vec![];
        paint_gaps(&boxes, parent, |i, g| {
            paint.extend([i as u8, match g {
                PositionedGap::PaintOrder => 1,
                PositionedGap::ViewportGeometry { constrained } => 2 + constrained as u8,
            }])
        });
        data.push(paint.len() as u8 / 2);
        data.extend(paint);
        let mut caption = vec![];
        caption_gaps(&boxes, parent, |i, t| caption.extend([i as u8, t as u8]));
        data.push(caption.len() as u8 / 2);
        data.extend(caption);
        for role in [false, true] {
            let mut keys = vec![];
            tree_gaps(&boxes, parent, core::iter::once(0), role, |k| {
                keys.push(match k {
                    "regions.container" => 1,
                    "nodes.parent.non-container" => 2,
                    "paint.border-current-colour" => 3,
                    "layout.depth" => 4,
                    _ => unreachable!(),
                })
            });
            data.push(keys.len() as u8);
            data.extend(keys);
        }
    }
}

fn inspected(data: &mut Vec<u8>, r: &mut Rng, all: &[V]) {
    let cases = 1500u32;
    data.extend(cases.to_le_bytes());
    for _ in 0..cases {
        let metadata = r.next() % 3 == 0;
        let declared = declarations(r, all);
        let kind = BoxKind {
            plain_text: false,
            text: false,
            button: false,
            button_box: false,
            control: false,
            field: false,
            image: false,
            metadata,
        };
        let bindings = declared.iter().map(|&(p, v)| BindingUse {
            name: "prop.style",
            style: Some((p, Some(v))),
            computed: None,
            computed_block_offset: false,
            text: false,
            written: true,
        });
        let mut grid = 0u8;
        let b = BoxStyle::inspect(kind, true, bindings, |key| {
            assert_eq!(key, "layout.border-width-grid");
            grid += 1;
        });
        data.push(metadata as u8);
        put(data, &declared);
        data.extend([grid, b.sized_image() as u8, b.viewport_with_zero_minima() as u8]);
    }
}

pub fn collect() {
    let mut r = Rng(0x0b0c5_7e1e);
    let all = corpus();
    let mut data = vec![];
    pairs(&mut data, &mut r, &all);
    inspected(&mut data, &mut r, &all);
    std::fs::write("box_style.bin", data).unwrap();
}
