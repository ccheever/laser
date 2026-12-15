#![allow(dead_code, unused_imports)]
include!("support.rs");
mod shapes_bridge {
    include!("bridge.rs");
}
#[path = "view-arms.rs"]
mod adapted;
mod linked;
mod original;
mod reference;
use census::Census;
use expr::Scope;
use plan::Plan;
use std::{hint::black_box, time::Instant};

#[derive(PartialEq, Copy, Clone)]
struct ComponentDefsId(u32);
struct Slot {
    def: ComponentDefsId,
}
#[derive(Copy,Clone)]
struct Range {
    start: u32,
    len: u32,
}
struct Def {
    props: Range,
    arm: ArmsId,
}
#[derive(Copy,Clone)]
struct Frame {
    action_props: Range,
    slots: Range,
}
impl Plan {
    fn component_def(&self, id: ComponentDefsId) -> Def {
        Def {
            props: Range {
                start: 0,
                len: id.0 % 4,
            },
            arm: ArmsId(id.0),
        }
    }
    fn def_frame(&self, id: ComponentDefsId) -> Option<Frame> {
        (id.0 % 2 == 0).then_some(Frame {
            action_props: Range { start: 0, len: 1 },
            slots: Range { start: 0, len: 1 },
        })
    }
}
fn body(_: &Plan, arm: ArmsId, _: &mut Census, scope: &Scope, _: bool) -> Result<String, String> {
    Ok(format!(
        "render({},{},{},{})",
        arm.0, scope.component_def_has_actions, scope.component_def_has_slot, scope.instances
    ))
}
fn main() {
    let k = std::env::args().nth(2).unwrap() == "k";
    let repeat: usize = std::env::args().nth(3).unwrap().parse().unwrap();
    let arms = std::env::var("WEB_SHAPES_BENCH").unwrap() == "arms400";
    let mut plan = Plan::default();
    plan.component_slots.push(Slot {
        def: ComponentDefsId(2),
    });
    let scope = Scope {
        instances: true,
        qualified_keys: true,
        ..Scope::default()
    };
    let branches = [
        (Some("[label]".to_string()), scope.clone()),
        (Some("[none]".to_string()), scope.clone()),
    ];
    let start = Instant::now();
    let (mut hash, mut peak, mut total) = (1u64, 0, 0);
    for _ in 0..repeat {
        let mut c = Census::default();
        c.data_regions = true;
        let mut names = vec![];
        for id in 0..400 {
            let value = if arms {
                let (kind, n) = match id % 3 {
                    0 => (RegionKind::Each, 1),
                    1 => (RegionKind::When, 2),
                    _ => (RegionKind::Match, 2),
                };
                let f = if k { adapted::emit } else { original::emit };
                fn key(_: &Scope) -> Result<String, String> {
                    Ok("row.id".into())
                }
                f(
                    black_box(&plan),
                    &mut c,
                    &scope,
                    id,
                    kind,
                    "items",
                    key,
                    "row",
                    Some("i"),
                    &branches[..n],
                    None,
                )
            } else {
                let id = ComponentDefsId((id % 50) as u32);
                let f = if k {
                    linked::ensure_factory
                } else {
                    reference::ensure_factory
                };
                f(black_box(&plan), id, &scope, &mut c, false, &mut body)
            };
            names.push(value.unwrap());
        }
        assert_eq!(c.emitted_component_defs.len(), if arms { 0 } else { 50 });
        assert_eq!(c.route_selectors.len(), if arms { 133 } else { 0 });
        total = 0;
        for s in names.iter().chain(&c.view_functions.bodies) {
            total += s.capacity();
            peak = peak.max(s.capacity());
            for b in s.bytes() {
                hash = hash.wrapping_mul(31).wrapping_add(b as u64);
            }
        }
    }
    println!(
        "{} {hash} {} {peak} {total}",
        start.elapsed().as_nanos(),
        repeat * 400
    );
}
