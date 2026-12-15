// Both builds run with unwinding so we can observe the state after a panic.
use exact_plan::{builder::PlanBuilder, *};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn refuses(f: impl FnOnce()) {
    assert!(catch_unwind(AssertUnwindSafe(f)).is_err());
    println!("refused");
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::Number);
    let opt = b.option(ty);
    let unit = b.constant(&Value::Unit);
    let slot = b.slot("value", opt, unit);
    b.mutation("set", slot, ty);
    b.resource("resource", "fetch", &[], ty, None);
    let mut p = b.plan().clone();
    assert!(p.persistable(ty) && p.persistable(opt));
    assert_eq!(p.owner_region(&p.slots[0]), None);
    assert_eq!(p.validate_mutation_slot(MutationsId(0)), Ok(()));
    p.arms.push(ArmsRow {
        region: RegionsId(4),
    });
    p.slots[0].owner = Some(ArmsId(0));
    assert_eq!(p.owner_region(&p.slots[0]), Some(RegionsId(4)));
    p.slots[0].ty = TypesId(100);
    assert!(matches!(
        p.validate_mutation_slot(MutationsId(0)),
        Err(PlanError::MutationSlotOwned { .. })
    ));
    p.slots[0].owner = Some(ArmsId(1));
    refuses(|| {
        p.owner_region(&p.slots[0]);
    });
    p.slots[0].owner = None;
    refuses(|| {
        let _ = p.validate_mutation_slot(MutationsId(0));
    });
    refuses(|| {
        let _ = p.validate_mutation_slot(MutationsId(1));
    });
    refuses(|| {
        p.persistable(TypesId(100));
    });
    p.types[opt.0 as usize].elem = Some(TypesId(100));
    refuses(|| {
        p.persistable(opt);
    });
    refuses(|| {
        let _ = p.fetch_parts(FetchPartsRange { start: 0, len: 1 });
    });
    refuses(|| {
        let _ = p.fetch_parts(FetchPartsRange { start: 1, len: 0 });
    });
    assert_eq!(
        p.fetch_parts(FetchPartsRange { start: 0, len: 0 }).count(),
        0
    );
    refuses(|| {
        p.clear_account_initials(&[ResourceSource::Account, ResourceSource::Runner]);
    });
    p.resources[0].each = ArgsRange { start: 0, len: 1 };
    refuses(|| {
        p.resource_each(&p.resources[0]);
    });
    let h = HandlersRow {
        event: EventKind::Message,
        action: ActionsId(0),
        args: ArgsRange { start: 0, len: 1 },
    };
    refuses(|| {
        p.view_event_name(&h);
    });
    let before = p.strings.len();
    refuses(|| {
        p.set_module_substitute(0, "absent-module");
    });
    refuses(|| {
        p.set_tool_face(1usize << 32, "absent-tool");
    });
    assert_eq!(p.strings.len(), before + 2);
    assert_eq!(&p.strings[before], "absent-module");
    assert_eq!(&p.strings[before + 1], "absent-tool");
    println!("ownership precedence, empty slice and interned suffix agree");
}
