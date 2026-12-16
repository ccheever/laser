// Build validated wire shapes with arbitrary payload bits, every kind byte,
// literal and open expressions, shadowing neighbours and skipped nodes.
use cl_mixed as k;
use exact_core_link as r;
use exact_plan::{
    BindingKind::{Prop, Style},
    BindingsRow, Code,
};
use std::collections::BTreeSet;

struct Random(u64);
impl Random {
    fn n(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % limit
    }
}
mod shared_bindings;

fn check_shared() {
    let mut checked = 0;
    for n in [1, 2, 3, 5] {
        let p = shared_bindings::plan(n);
        let expected = r::plan_tier2_text_promotions(&p);
        assert_eq!(expected.len(), n);
        assert_eq!(expected, k::plan_tier2_text_promotions(&p));
        assert_eq!(r::plan_needs_tier2_text(&p), k::plan_needs_tier2_text(&p));
        for skip in [None, Some(BTreeSet::new()), Some(BTreeSet::from([0]))] {
            assert_eq!(
                r::tier2::promotions_skipping(&p, skip.as_ref()),
                k::tier2::promotions_skipping(&p, skip.as_ref())
            );
        }
        checked += 1;
    }
    println!("shared_plans={checked}");
}
// The optimizer may resolve signed-zero ties differently across hosts.
// Inversion makes the sign observable before the final narrowing to points.
fn host_limits() {
    use exact_core_layout::math::{
        MathOp::{Invert, Viewport, ViewportF64},
        ViewportAxis::{Max, Min},
    };
    let mut probes = 0;
    for x in [0f32, -0.] {
        for y in [0f32, -0.] {
            let [a, b] = std::hint::black_box([x, y]);
            for (axis, zero) in [(Min, a.min(b)), (Max, a.max(b))] {
                for op in [Viewport(axis, 100.), ViewportF64(axis, 100.)] {
                    let calc = k::eval_font_ops(&[op, Invert(0)], 1, [a, b], 16., 16.).unwrap();
                    assert_eq!(
                        calc.points > 0.,
                        zero.is_sign_positive(),
                        "{a:?} {b:?} {axis:?}"
                    );
                    probes += 1;
                }
            }
        }
    }
    let max = u32::MAX as usize;
    for (n, next) in [(1 << 30, 1 << 31), (1 << 31, max), (max - 1, max)] {
        assert_eq!(k::loan_size(n), next);
    }
    println!("signed_zero={probes} loan_growth=3");
}
fn main() {
    host_limits();
    check_shared();
    store_checks();
    border_checks(&mut Random(0x36981));
    easing_checks(&mut Random(0xaa3328));
    padding_checks(&mut Random(0x47113));
    fetch_checks(&mut Random(0x16826));
    let mut challenged = 0;
    let mut p = contract::compile("component App:\n  view:\n    text \"hi\"\n").unwrap();
    let strings = [
        "",
        " ",
        "\u{2003}none\n",
        "Initial",
        "unsET",
        "1e-39",
        "1.000001",
        "0.99999",
        "\u{a0}-1.2345678",
        "0%",
        "0px",
        "0.0",
        "select",
        "audio",
        "video",
        "none",
        "symbol:x",
        "tab",
        "tablist",
        "drag",
        "anywhere",
        "balance",
        "justify",
        "inline",
        "left soft",
        "hard",
        "glass",
        "filled",
        "top bottom",
        "exact-gesture",
        "0.1",
        "🪴",
        "alertdialog",
        "/",
        "//x",
        "\nü\u{0}",
    ];
    let base = p.strings.len();
    for s in strings {
        p.strings.push(s);
    }
    let mut random = Random(0x51a7_0018_319b);
    let mut plans = 0;
    let mut checks = 0;
    let mut active = 0;
    let empty = BTreeSet::new();
    let skipped = BTreeSet::from([0]);
    let mut node = p.nodes.iter().next().unwrap().clone();
    node.parent = None;
    node.arm = None;
    node.handlers = Default::default();
    node.bindings.start = 0;
    let mut shared = 0;
    for i in 0..1_000_000 {
        let n = 1 + random.n(4);
        let copies = [1, 2, 3, 5][i % 4];
        shared += usize::from(copies > 1);
        node.bindings.len = n as u32;
        node.node_type = if i % 3 == 0 {
            i as u8
        } else {
            [1, 2, 3, 4, 5, 7, 8, 12][random.n(8)]
        };
        p.nodes.to_mut().clear();
        p.nodes.to_mut().resize(copies, node.clone());
        p.bindings.to_mut().clear();
        p.code.to_mut().clear();
        for _ in 0..n {
            let mut raw = vec![];
            let kind = if random.n(4) == 0 { Prop } else { Style };
            let id = match kind {
                Prop => {
                    let ids = [14, 15, 21, 33, 54, 69, 216, 217, 303, 238, 46, 45];
                    ids[random.n(ids.len())]
                }
                Style => {
                    let ids = [
                        6, 7, 8, 9, 13, 31, 43, 57, 60, 68, 87, 92, 93, 94, 111, 141, 142, 144,
                        158, 168, 179, 204, 212, 213, 234, 255,
                    ];
                    ids[random.n(ids.len())]
                }
            };
            match random.n(10) {
                0 => raw.push(3),
                1 => raw.extend([1, random.n(2) as u8]),
                2 => {
                    raw.push(0);
                    raw.extend_from_slice(&random.0.to_le_bytes())
                }
                3 => {
                    raw.extend([1, 0, 39]);
                    raw.push(3)
                }
                _ => {
                    raw.push(2);
                    raw.extend_from_slice(&((base + random.n(strings.len())) as u32).to_le_bytes())
                }
            }
            raw.push(40);
            let expr = Code {
                offset: p.code.len() as u32,
                len: raw.len() as u32,
            };
            p.code.to_mut().extend(raw);
            p.bindings.to_mut().push(BindingsRow {
                kind,
                id,
                expr,
                written: true,
            });
        }
        macro_rules! pair {
            ($label:expr,$left:expr,$right:expr) => {{
                let before = cl_abi::CALLS.load(std::sync::atomic::Ordering::Relaxed);
                let (want, got) = ($left, $right);
                assert_eq!(
                    want,
                    got,
                    "{} case={i} node={:?} bindings={:?} bytes={:?}",
                    $label,
                    p.nodes.to_mut()[0],
                    p.bindings.to_mut(),
                    p.code
                );
                assert!(cl_abi::CALLS.load(std::sync::atomic::Ordering::Relaxed) > before);
                if matches!(
                    $label,
                    "plan_needs_tier2_text" | "plan_tier2_text_promotions" | "promotions_skipping"
                ) {
                    cl_abi::arm($label);
                    let changed = $right;
                    assert!(
                        cl_abi::finish() && changed != want,
                        "unused K reply {} case={i}",
                        $label
                    );
                    challenged += 1;
                }
                checks += 1;
            }};
        }
        macro_rules! flags { ($($f:ident),*)=>{$(pair!(stringify!($f),r::$f(&p),k::$f(&p));)*}; }
        flags!(
            plan_uses_material,
            plan_uses_scroll_edge,
            plan_uses_video,
            plan_uses_select,
            plan_uses_standalone_translate,
            plan_uses_native_tab_bar,
            plan_uses_dialogs,
            plan_uses_hrefs,
            plan_needs_tier2_text
        );
        pair!(
            "plan_tier2_text_promotions",
            r::plan_tier2_text_promotions(&p),
            k::plan_tier2_text_promotions(&p)
        );
        let excluded = if i % 2 == 0 { &empty } else { &skipped };
        pair!(
            "promotions_skipping",
            r::tier2::promotions_skipping(&p, Some(excluded)),
            k::tier2::promotions_skipping(&p, Some(excluded))
        );
        pair!(
            "refresh",
            r::refresh_sites(&p).collect::<Vec<_>>(),
            k::refresh_sites(&p).collect::<Vec<_>>()
        );
        pair!(
            "press",
            r::press_feedback_bindings(&p).collect::<Vec<_>>(),
            k::press_feedback_bindings(&p).collect::<Vec<_>>()
        );
        pair!(
            "animations",
            r::animation_bindings(&p).collect::<Vec<_>>(),
            k::animation_bindings(&p).collect::<Vec<_>>()
        );
        flags!(
            plan_uses_gradient,
            plan_uses_box_shadow,
            plan_uses_translate
        );
        active += usize::from(r::plan_uses_press_feedback(&p));
        plans += 1;
    }
    assert!(shared > 0);
    println!("shared_ranges={shared}");
    assert_eq!(challenged, 3 * plans);
    println!("tier_challenges={challenged} plans={plans} comparisons={checks} press_hits={active}");
}

fn fetch_checks(random: &mut Random) {
    let mut runs = 0;
    for i in 0..100_000 {
        let ids = (0..random.n(22))
            .map(|_| {
                if i % 2 == 0 {
                    random.n(16) as u32
                } else {
                    random.n(u32::MAX as usize) as u32
                }
            })
            .collect::<Vec<_>>();
        let a = (i % 9 == 0, i & 1 != 0, i & 2 != 0);
        assert_eq!(
            probes::fetch_test(a.0, a.1, a.2, &ids),
            k::fetch_test(a.0, a.1, a.2, &ids),
            "{ids:?}"
        );
        runs += 1;
    }
    println!("fetch_links={runs}");
}

fn padding_checks(random: &mut Random) {
    let mut runs = 0;
    for i in 0..1_000_000 {
        let mut code = Vec::new();
        for _ in 0..random.n(9) {
            match random.n(9) {
                0..=3 => code.extend([2, random.n(4) as u8, 0, 0, 0]),
                4 => code.extend([29, random.n(32) as u8, 0, 0, 0]),
                5 => code.push(3),
                6 => code.push(39),
                _ => code.push(40),
            }
        }
        if i % 11 == 0 {
            code.push(255);
        }
        if i % 7 == 0 {
            code.pop();
        }
        let id = 5 + random.n(6) as u16;
        let refuse = i % 3 == 0;
        assert_eq!(
            probes::padding_test(id, &code, refuse),
            k::padding_test(id, &code, refuse),
            "{id} {code:?}"
        );
        runs += 1;
    }
    println!("padding_programs={runs}");
}

fn easing_checks(random: &mut Random) {
    let mut runs = 0;
    let special = [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        f32::from_bits(1) as f64,
        -(f32::from_bits(1) as f64),
        1.,
        1.00000001,
        1.0000001,
        -1.,
        f64::MAX,
    ];
    for i in 0..1_000_000 {
        let mut points = [0.5f64.to_bits(); 4];
        if i < special.len() * 4 {
            points[i % 4] = special[i / 4].to_bits();
        } else {
            for p in &mut points {
                *p = if random.n(3) == 0 {
                    special[random.n(special.len())].to_bits()
                } else {
                    random.n(usize::MAX) as u64
                };
            }
        }
        assert_eq!(
            probes::ease_test(5, points),
            k::ease_test(5, points),
            "{points:x?}"
        );
        runs += 1;
    }
    println!("easings={runs}");
}

fn border_checks(random: &mut Random) {
    let mut runs = 0;
    for _ in 0..1_000_000 {
        let edits = (0..random.n(33))
            .map(|_| random.n(256) as u32)
            .collect::<Vec<_>>();
        assert_eq!(
            probes::border_test(&edits),
            k::border_test(&edits),
            "{edits:?}"
        );
        runs += 1;
    }
    println!("border_sequences={runs}");
}

fn store_checks() {
    use dimension_rows::dimension_row;
    use exact_kernel_style::style::{
        Dimension as D, Edge, IntrinsicSize as I, Region, SegmentVar, ViewportUnit,
    };
    let mut dims = vec![
        D::Auto,
        D::Intrinsic(I::MinContent),
        D::Intrinsic(I::MaxContent),
        D::Intrinsic(I::FitContent),
    ];
    let values = [
        0.,
        -0.,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::from_bits(1),
        1.25,
    ];
    for x in values {
        dims.extend([D::Points(x), D::Percent(x)]);
        for y in values {
            dims.push(D::Calc(x, y));
        }
        for edge in Edge::ALL {
            dims.push(D::Env(edge, x));
            for r in Region::ALL {
                dims.push(D::Region(r, edge, x));
            }
        }
        for v in SegmentVar::ALL {
            dims.push(D::Segment(v, 1, 255, x));
        }
        for u in ViewportUnit::ALL {
            dims.push(D::Viewport(u, x));
        }
    }
    let mut patch = exact_kernel_style::StyleProps::default();
    for s in ["min(10px, 50%)", "max(10px, 50%)"] {
        let id = exact_kernel_style::StyleId::Width;
        patch
            .set_dynamic(id, &exact_kernel_style::StyleValue::Text(s.into()))
            .unwrap();
        let exact_kernel_style::RowValue::Dimension(d) = patch.get(id) else {
            panic!()
        };
        assert!(matches!(d, D::Compare(_)));
        dims.push(d);
    }
    let mut n = 0;
    for d in dims.iter().chain(dims.iter().rev()) {
        let i = probes::intern_dimension(d.clone());
        assert_eq!(i, k::intern_dimension(d.clone()));
        let a = probes::math_dimension(i).unwrap();
        let b = k::math_dimension(i).unwrap();
        assert_eq!(dimension_row(&a), dimension_row(&b));
        if matches!(a, D::Compare(_)) {
            assert!(a == b);
        }
        n += 1;
    }
    for id in [0, u32::MAX] {
        assert!(probes::math_dimension(id).is_none() && k::math_dimension(id).is_none());
    }
    println!("stored_dimensions={n}");
}

mod dimension_rows;
