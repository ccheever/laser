use crate::projection::{enclosing_arm, enclosing_region_arm, props};
fn frame(id: Option<ArmsId>) -> u32 {
    id.map_or(0, |a| a.0 + 1)
}

fn inputs(plan: &Plan, single: Option<(Code, Option<ArmsId>)>, href: bool) -> Packet {
    let mut p = Packet::default();
    p.simple(32, plan.router.map_or(0, |s| s.0 + 1), 0, 0);
    for (i, t) in plan.types.iter().enumerate() {
        let kind = match t.kind {
            TypeKind::List => 1,
            TypeKind::Option => 2,
            _ => 0,
        };
        p.row(
            33,
            i as u32,
            kind,
            t.elem.map_or(0, |e| e.0 + 1),
            plan.str(t.name),
            "",
            &[],
        );
        for (j, id) in t.fields.iter().enumerate() {
            let f = &plan.fields[id.0 as usize];
            p.row(34, i as u32, j as u32, f.ty.0, plan.str(f.name), "", &[]);
        }
    }
    for (i, s) in plan.slots.iter().enumerate() {
        p.simple(35, i as u32, s.ty.0, 0)
    }
    for (i, s) in plan.derives.iter().enumerate() {
        p.row(
            36,
            i as u32,
            s.ty.0,
            frame(s.owner),
            "",
            "",
            plan.code(s.body),
        );
    }
    for (i, s) in plan.resources.iter().enumerate() {
        p.simple(37, i as u32, s.ty.0, 0);
        if href {
            for c in crate::active::resource_inputs(plan, s) {
                p.row(39, i as u32, 0, 0, "", "", plan.code(c));
            }
        }
    }
    for (i, a) in plan.arms.iter().enumerate() {
        let r = plan.region(a.region);
        let kind = match r.kind {
            RegionKind::Each => 1,
            RegionKind::Match => 2,
            _ => 0,
        };
        p.row(
            38,
            i as u32 + 1,
            kind,
            frame(enclosing_region_arm(plan, r)),
            "",
            "",
            plan.code(r.subject),
        )
    }
    if let Some((code, arm)) = single {
        p.row(40, 1, 0, frame(arm), "", "", plan.code(code))
    } else if href {
        for (site, _) in plan.view_nodes() {
            if let Some(b) = props::binding(plan, site, exact_kernel_style::PropId::Href) {
                p.row(
                    40,
                    site as u32 + 1,
                    2,
                    frame(enclosing_arm(plan, NodesId(site as u32))),
                    "",
                    "",
                    plan.code(b.expr),
                )
            }
        }
    } else {
        for (i, n) in plan.nodes.iter().enumerate() {
            let arm = frame(enclosing_arm(plan, NodesId(i as u32)));
            if let Some(a) = n.arm {
                p.simple(41, i as u32 + 1, plan.arm(a).region.0, 0)
            }
            for b in n.bindings.iter() {
                p.row(
                    40,
                    i as u32 + 1,
                    0,
                    arm,
                    "",
                    "",
                    plan.code(plan.binding(b).expr),
                )
            }
        }
        for (i, r) in plan.regions.iter().enumerate() {
            for c in [r.subject, r.key] {
                p.row(
                    40,
                    i as u32,
                    1,
                    frame(enclosing_region_arm(plan, r)),
                    "",
                    "",
                    plan.code(c),
                )
            }
        }
    }
    p
}
