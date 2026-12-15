use exact_core_plan::{native_tables as t, presentation as p};
use exact_plan::{
    ActionsId, BindingKind, BindingsRow, EventKind, Opcode, asm::Asm, builder::PlanBuilder,
};

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn words(s: &[u32]) -> String {
    hex(&s.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn binding(b: &mut PlanBuilder, kind: BindingKind, id: u16, s: &str) -> BindingsRow {
    let mut a = Asm::new();
    if s == "<none>" {
        a.op(Opcode::None, &[]);
    } else if let Some(n) = s.strip_prefix('#') {
        a.number(n.parse().unwrap());
    } else {
        a.str(b.str(s));
    }
    BindingsRow {
        kind,
        id,
        expr: b.code(a),
        written: true,
    }
}
fn angle(a: Option<f32>) -> u64 {
    a.map_or(0, |x| 1 << 32 | u64::from(x.to_bits()))
}

fn main() {
    for kind in [BindingKind::Prop, BindingKind::Style] {
        let mut data = Vec::new();
        for id in 0..=320 {
            let mut b = PlanBuilder::new(0, 0);
            let row = binding(&mut b, kind, id, "cover");
            b.node(0, None, None, 0, &[row.clone()], &[], None);
            let plan = b.plan();
            data.extend([
                t::selection_for_native(plan, false),
                t::selection_for_native(plan, true),
                p::selects(&row) as u8,
                t::literal_viewport_cover(plan, &row) as u8,
                t::binding_is_refreshing(plan, exact_plan::BindingsId(0)) as u8,
            ]);
        }
        println!("tables\t{}\t{}", kind as u8, hex(&data));
    }
    let owners: Vec<_> = (0..=255).map(|id| t::is_refresh_owner(id) as u8).collect();
    println!("owners\t{}", hex(&owners));
    for id in [121, 120] {
        let mut b = PlanBuilder::new(0, 0);
        let row = binding(&mut b, BindingKind::Prop, id, "<none>");
        let node = b.node(0, None, None, 0, &[row], &[], None);
        println!(
            "none\t{id}\t{}",
            t::node_binds_refreshing(b.plan(), &b.plan().node(node))
        );
    }
    for (id, values) in [
        (83, &["auto", "none", "pan-x", "pan-y", "pan", "Pan-y"][..]),
        (
            153,
            &["round", "squircle", "-exact-continuous", "continuous"],
        ),
        (
            62,
            &[
                "0",
                "none",
                "90deg",
                "180deg",
                "360deg",
                "540deg",
                "-540deg",
                "720deg",
                "1turn",
                "-0.25turn",
                "1.5rad",
                "X 45deg",
                "0 0 -2 22deg",
                "z 13",
                "0 0 0 4",
                "#35",
                "#1e40",
                "invalid",
            ],
        ),
        (
            157,
            &["45deg y", "0 0 -1 90deg", "2 0 0 1turn", "none", "", "#-0"],
        ),
        (
            76,
            &[
                "scale 1s linear",
                "translate 0.1s, opacity 25ms ease-out 3ms",
                "height 2s ease-in",
                "background-color 3s ease-in-out",
                "opacity 1s cubic-bezier(0.1,-2,0.3,4)",
                "scale 1s, scale 2s",
                "scale 2s, color 1s",
                "scale -exact-spring()",
                "opacity 1s steps(2)",
                "none",
                "all 1s",
                "opacity 1e40s",
                "opacity 1s 1e39s",
                "opacity 1s -1e39s",
                "opacity 1s 3.5e38s",
                "opacity 1s 3.4e38s",
                "opacity 1s -3.4e38s",
                "all 1s cubic-bezier(0, 1, 1, 1e309)",
                "all 1s cubic-bezier(0, 1, 1, 1e39)",
                "all 1s cubic-bezier(0, 1, 1, 3.4e38)",
                "all 1s cubic-bezier(0, 1e39, 1, 1)",
                "opacity 1s cubic-bezier(0, 1, 1, 1e309)",
                "opacity 1s cubic-bezier(0, 1, 1, 1e39)",
                "opacity 1s cubic-bezier(0, 1, 1, 3.4e38)",
                "opacity 1s cubic-bezier(0, 1e39, 1, 1)",
                "unknown",
                "",
            ],
        ),
        (
            143,
            &[
                "none",
                "all 1s",
                "layout 300ms linear",
                "layout 1s, layout 2s",
                "translate 1s",
                "all 1s steps(2)",
                "bad",
            ],
        ),
        (117, &["left top"]),
        (61, &["none"]),
        (127, &["auto"]),
    ] {
        for s in values {
            let mut b = PlanBuilder::new(0, 0);
            let row = binding(&mut b, BindingKind::Style, id, s);
            let node = b.node(0, None, None, 0, &[row.clone()], &[], None);
            let plan = b.plan();
            let policies = p::resolve(plan);
            let mut data = vec![policies.len() as u32];
            for (_, r) in &policies {
                data.extend([
                    r.continuous as u32,
                    r.touch,
                    r.transitions,
                    r.rotation.is_some() as u32,
                ]);
                let (xyz, a) = r.rotation.unwrap_or_default();
                data.extend(xyz.map(f32::to_bits));
                data.push(a.to_bits());
                for t in r.timing.iter().chain([&r.layout, &r.background]) {
                    data.extend([
                        t.duration.to_bits(),
                        t.delay.to_bits(),
                        t.curve,
                        t.x1.to_bits(),
                        t.y1.to_bits(),
                        t.x2.to_bits(),
                        t.y2.to_bits(),
                        t.stiffness.to_bits(),
                        t.damping.to_bits(),
                        t.mass.to_bits(),
                    ]);
                }
            }
            println!(
                "style\t{id}\t{}\t{}\t{}\t{}\t{}\t{}",
                hex(s.as_bytes()),
                p::carries(plan, &row),
                angle(p::planar_rotation(plan, &row)),
                p::uses_layout_motion(plan),
                p::scale_origin(plan, &plan.node(node), &row),
                words(&data)
            );
        }
    }
    for mask in 0..128 {
        let r = p::Presentation {
            rotation: (mask & 1 != 0).then_some((
                [if mask & 2 != 0 { 1. } else { 0. }, 0., -1.],
                if mask & 4 != 0 { 35. } else { 0. },
            )),
            continuous: mask & 8 != 0,
            touch: mask & 16,
            transitions: mask & 32,
            target: mask & 64 != 0,
            ..Default::default()
        };
        println!(
            "styled\t{mask}\t{}\t{}",
            r.styled(),
            angle(r.planar_rotation())
        );
    }
    for m in 0..128u32 {
        let mut b = PlanBuilder::new(0, 0);
        let mut nodes = Vec::new();
        let mut events = Vec::new();
        let mut parent = None;
        for i in 0..3 {
            let mut rows = Vec::new();
            let mut handlers = Vec::new();
            let mut desc = [
                parent.map_or(u32::MAX, |id: exact_plan::NodesId| id.0),
                u32::MAX,
                u32::MAX,
                u32::MAX,
                0,
                2,
                0,
            ];
            if (i == 0 && m & 1 != 0) || (i == 1 && m & 2 != 0) {
                let matches = b.str("target").0;
                desc[1] = matches;
                rows.push(binding(&mut b, BindingKind::Prop, 44, "target"));
            }
            if i == 2 {
                desc[4] = (m >> 2) & 3;
                for (j, id) in [75, 76].into_iter().enumerate() {
                    if desc[4] & (1 << j) != 0 {
                        desc[2 + j] = b.str("target").0;
                        rows.push(binding(&mut b, BindingKind::Prop, id, "target"));
                    }
                }
                for (bit, kind) in [
                    (16, EventKind::Heightrelease),
                    (32, EventKind::Transformrelease),
                    (64, EventKind::Transformgeometry),
                    (4, EventKind::Pan),
                    (8, EventKind::Panrelease),
                    (2, EventKind::Pancancel),
                ] {
                    if m & bit != 0 {
                        events.push(kind as u8);
                        handlers.push((kind, ActionsId(0), &[][..]));
                    }
                }
            }
            desc[6] = events.len() as u32;
            nodes.extend(desc);
            parent = Some(b.node(0, parent, None, i, &rows, &handlers, None));
        }
        let plan = b.plan();
        let mut expected = Vec::new();
        for (i, r) in &p::resolve(plan) {
            expected.extend([*i, r.depth, r.photo as u32, r.touch, r.target as u32]);
        }
        let mut invalid = Vec::new();
        for (i, reason) in p::invalid_handles(plan) {
            invalid.extend([i, if reason == "transformDragFor" { 76 } else { 75 }]);
        }
        println!(
            "nodes\t{}\t{}\t{}\t{}\t{}",
            words(&nodes),
            hex(&events),
            words(&expected),
            words(&invalid),
            p::hears_pan(plan)
        );
    }
}
