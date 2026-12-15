use exact_core_plan::paint::{
    PaintField as F, PaintInputs, PaintOp as P, PaintValue as V, ScopeColor as S, Tint as T,
    VectorColor as C,
};

fn record(id: u32, a: u32, b: u32, sub: u32, op: P) {
    let (tag, x, y, m) = match op.value {
        V::None => (0, 0, 0, 0),
        V::Current => (1, 0, 0, 0),
        V::Pair([x, y]) => (2, x, y, 0),
        V::Origin([x, y], m) => (3, x, y, m),
        V::Fit(n) => (4, n, 0, 0),
        V::Index(n) => (5, n.unwrap_or_default() as u32, n.is_some() as u32, 0),
        V::Opacity(n) => (6, n, 0, 0),
        V::Role(n) => (7, n as u32, 0, 0),
        V::Points(n) => (8, n, 0, 0),
        V::Em(n) => (9, n, 0, 0),
        V::Percent(n) => (10, n, 0, 0),
    };
    println!(
        "op\t{id}\t{a}\t{b}\t{sub}\t{}\t{tag}\t{x}\t{y}\t{m}",
        super::encode(op.field)
    );
}
pub fn emit() {
    for i in [0usize, 3, 4, u32::MAX as usize, usize::MAX] {
        let op = P::border(i, [3, 7]);
        let F::Border(index) = op.field else {
            unreachable!()
        };
        for j in [i, i.wrapping_add(1), i & 0x00ff_ffff] {
            println!("indexed\t{i}\t{j}\t{index}\t{}", op == P::border(j, [3, 7]));
        }
    }
    for (id, ctor) in [
        (1, P::opacity as fn(u32) -> P),
        (9, P::symbol_rendering),
        (10, P::fit),
        (16, P::translate_z),
        (19, P::foreground_blur),
        (20, P::press_haptic),
        (21, P::scale),
        (22, P::color_scheme),
        (26, P::scroll_edge_effect),
        (27, P::scroll_edge_hidden),
        (28, P::press_opacity),
        (29, P::press_opacity_to),
        (30, P::press_scale),
    ] {
        for n in [0, 0x80000000, 0x7fc01234, u32::MAX] {
            record(id, n, 0, 0, ctor(n));
        }
    }
    for n in [None, Some(0), Some(i32::MIN), Some(i32::MAX), Some(-1)] {
        record(
            0,
            n.unwrap_or(72) as u32,
            0,
            n.is_some() as u32,
            P::z_index(n),
        );
    }
    let pair = [0x12345678, 0xfedcba98];
    let [a, b] = pair;
    for (id, ctor) in [
        (2, P::background as fn([u32; 2]) -> P),
        (14, P::translate),
        (15, P::translate_percent),
        (25, P::glass_tint),
        (31, P::press_background_color),
    ] {
        record(id, a, b, 0, ctor(pair));
    }
    for x in [-120f32, -20.] {
        record(14, x.to_bits(), 0, 0, P::translate([x.to_bits(), 0]));
    }
    for side in 0..4 {
        record(3, a, b, side as u32, P::border(side, pair));
        record(4, 7, 8, side as u32, P::border_current(side));
        for n in [0f32, 1., 4., 8., 10., 100.] {
            for (id, ctor) in [
                (11, P::points as fn(usize, u32) -> P),
                (12, P::em),
                (13, P::percent),
            ] {
                record(id, n.to_bits(), 0, side as u32, ctor(side, n.to_bits()));
            }
        }
        let f = F::Border(side);
        record(7, 255, 0, super::encode(f), P::role(f, 255));
        record(17, a, b, side as u32, P::transform_origin(pair, side as u8));
    }
    for f in [F::Background, F::Corner(3), F::Stroke, F::Opacity] {
        record(7, 1, 0, super::encode(f), P::role(f, 1));
    }
    for (i, c, n) in [
        (0, C::None, 0),
        (1, C::Current, 0),
        (2, C::Pair(pair), a),
        (3, C::Role(65), 65),
    ] {
        record(5, n, b, i, P::fill(c));
        record(6, n, b, i, P::stroke(c));
    }
    for (i, t, n) in [
        (0, T::Current, 0),
        (1, T::Pair(pair), a),
        (2, T::Role(4), 4),
    ] {
        record(8, n, b, i, P::tint(t));
    }
    for (i, c) in [(0, S::Auto), (1, S::Inherit), (2, S::Pair(pair))] {
        record(23, a, b, i, P::accent_color(c));
    }
    for yes in [false, true] {
        record(18, yes as u32, 0, 0, P::skip_transition(yes));
        record(24, a, b, yes as u32, P::caret_color(yes.then_some(pair)));
    }
    for kind in [0, 1, 2, 3, u32::MAX] {
        for rendering in [0, 1, 2, 3, u32::MAX] {
            for count in 0..=3 {
                let mut p = PaintInputs::default();
                p.symbol_rendering = rendering;
                if count > 0 {
                    p.symbol_palette = Some(vec![[1, 2, 3]; count].into());
                }
                let (mode, s) = p.symbol(kind);
                println!(
                    "symbol\t{kind}\t{rendering}\t{count}\t{}",
                    (s.len() as u64) << 32 | mode as u64
                );
            }
        }
    }
}
