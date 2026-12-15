use super::{dimension_rows::dimension_row, math_words::math_words};
use exact_core_layout::math::MathOp;
use exact_kernel_style::style::{
    Dimension as D, Edge, IntrinsicSize, Region, SegmentVar, ViewportUnit,
};
include!("../vendor/engine/core-layout/oracle/adapter/font.rs");
// These frozen cases have the same answer under both zero tie policies.
// Replay both modes. The native adapter separately uses the host bit.
fn frozen_font_words(ops: &[MathOp], i: u16, v: [f32; 2], root: f32, parent: f32) -> Vec<u32> {
    let mut words = font_words(ops, i, v, root, parent);
    words[0] &= 0xffff;
    words
}
fn font_edges() {
    use exact_core_layout::math::{
        eval_font_ops,
        ViewportAxis::{Max, Min},
    };
    use MathOp::{Invert, Px, Viewport, ViewportF64};
    let case = |ops: &[MathOp], v: [f32; 2]| {
        let i = ops.len() as u16 - 1;
        let src = frozen_font_words(ops, i, v, 16., 16.);
        let f = eval_font_ops(ops, i, v, 16., 16.).unwrap();
        let dst = [
            1,
            f.points.to_bits(),
            f.reads_root as u32 | ((f.reads_parent as u32) << 1) | ((f.reads_viewport as u32) << 2),
        ];
        println!("{}", serde_json::json!(["font_eval", src, dst]));
    };
    for (axis, v) in [(Min, [0., -0.]), (Max, [-0., 0.])] {
        for op in [Viewport(axis, 100.), ViewportF64(axis, 100.)] {
            case(&[op, Invert(0)], v);
            for env in [
                [f32::NAN, 500.],
                [500., f32::NAN],
                [f32::NAN, f32::NAN],
                [500., 600.],
                [600., 500.],
            ] {
                case(&[op], env)
            }
        }
    }
    for px in [
        -0.,
        0.,
        -1.,
        33554430.,
        33554432.,
        33554433.,
        33554434.,
        33554435.,
        33554436.,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
    ] {
        case(&[Px(px)], [0., 0.])
    }
}
pub fn cases() {
    font_edges();
    let mut dims = vec![
        D::Auto,
        D::Auto,
        D::Intrinsic(IntrinsicSize::MinContent),
        D::Intrinsic(IntrinsicSize::FitContent),
        D::Points(0.),
        D::Points(-0.),
        D::Points(1.5),
        D::Points(f32::NAN),
        D::Points(f32::NAN),
        D::Percent(12.),
        D::Calc(10., -2.),
        D::Calc(10., -2.),
        D::Env(Edge::Top, 1.),
        D::Env(Edge::Bottom, 0.),
        D::Region(Region::LayoutMargins, Edge::Top, -0.),
        D::Region(Region::LayoutMargins, Edge::Top, 1.),
        D::Segment(SegmentVar::Height, 2, 3, 0.),
        D::Segment(SegmentVar::Height, 2, 3, 2.),
    ];
    dims.extend(ViewportUnit::ALL.map(|u| D::Viewport(u, 12.)));
    let mut table = Vec::new();
    let mut ids = vec![];
    let mut keys = vec![];
    let size_of_set = dims.len();
    for dim in dims.clone().into_iter().chain(dims) {
        let row = dimension_row(&dim);
        let id = probes::intern_dimension(dim.clone());
        if id as usize > table.len() {
            table.push(row);
        }
        assert_eq!(
            dimension_row(&probes::math_dimension(id).unwrap()),
            table[id as usize - 1]
        );
        ids.push(id);
        keys.push(row);
        if keys.len() <= size_of_set {
            for size in [0, 65535, 65536] {
                let mut ops = vec![exact_core_layout::math::MathOp::Auto; size];
                let root = probes::lower_dimension(&dim, &mut ops);
                if size == 0 {
                    if let Some(i) = root {
                        let src = frozen_font_words(&ops, i, [321.5, 753.25], 17.25, 19.);
                        let dst = probes::resolve_font(id).map_or([0; 3], |f| {
                            [
                                1,
                                f.points.to_bits(),
                                (f.reads_root as u32)
                                    | ((f.reads_parent as u32) << 1)
                                    | ((f.reads_viewport as u32) << 2),
                            ]
                        });
                        println!("{}", serde_json::json!(["font_eval", src, dst]));
                    }
                }
                let op = root.map(|i| math_words(ops[i as usize]));
                println!("{}", serde_json::json!(["dimension", row, size, root, op]));
            }
        }
    }
    assert!(probes::math_dimension(0).is_none());
    assert!(probes::math_dimension(table.len() as u32 + 1).is_none());
    println!("{}", serde_json::json!(["table", keys, ids]));
}
