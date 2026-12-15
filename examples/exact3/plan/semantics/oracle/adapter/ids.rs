// Public queries accept slots and route guards before wire admission.
use exact_plan::{builder::PlanBuilder, *};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut builder = PlanBuilder::new(0, 0);
    let number = builder.primitive(TypeKind::Number);
    let unit = builder.constant(&Value::Unit);
    builder.slot("state", number, unit);
    let name = builder.str("route");
    let mut p = builder.plan().clone();
    p.slots[0].owner = Some(ArmsId(0));
    p.arms.push(ArmsRow {
        region: RegionsId(0),
    });
    let mut failed = false;
    for id in [0, u32::MAX - 2, u32::MAX - 1, u32::MAX] {
        p.arms[0].region = RegionsId(id);
        let got = catch_unwind(AssertUnwindSafe(|| p.owner_region(&p.slots[0])));
        println!("owner {id} {got:?}");
        failed |= !matches!(got,Ok(Some(RegionsId(value))) if value==id);
    }
    p.slots[0].owner = None;
    assert_eq!(p.owner_region(&p.slots[0]), None);
    p.slots[0].owner = Some(ArmsId(u32::MAX));
    let invalid = catch_unwind(AssertUnwindSafe(|| p.owner_region(&p.slots[0])));
    failed |= invalid.is_ok();
    assert_eq!(p.route_hold_slot(), None);
    let guard = RouteGuardsRow {
        route: RoutesId(0),
        predicate: unit,
        redirect_to: RoutesId(0),
        slot_name: name,
        resources: name,
        pending_component: name,
        hold_slot: None,
    };
    p.route_guards.push(guard.clone());
    for id in [0, u32::MAX - 2, u32::MAX - 1, u32::MAX] {
        p.route_guards.truncate(1);
        p.route_guards.push(RouteGuardsRow {
            hold_slot: Some(SlotsId(id)),
            ..guard.clone()
        });
        p.route_guards.push(RouteGuardsRow {
            hold_slot: Some(SlotsId(9)),
            ..guard.clone()
        });
        let got = p.route_hold_slot();
        println!("hold {id} {got:?}");
        failed |= got != Some(SlotsId(id));
    }
    p.route_guards.clear();
    p.route_guards.push(RouteGuardsRow {
        hold_slot: Some(SlotsId(u32::MAX)),
        ..guard
    });
    let single = p.route_hold_slot();
    assert_eq!(single, Some(SlotsId(u32::MAX)), "single maximum hold slot");
    assert!(!failed);
}
