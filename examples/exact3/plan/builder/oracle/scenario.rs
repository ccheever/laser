use exact_plan::{
    builder::{Face, PlanBuilder},
    *,
};

// Deliberately observe the candidate before finish. This exercises the
// complete mutation sequence independently of policy cross-checks.
fn main() {
    presence();
    let mut b = PlanBuilder::new(13, 29);
    let num = b.primitive(TypeKind::Number);
    let unit = b.primitive(TypeKind::Unit);
    let yes = b.constant(&Value::Bool(true));
    let no = b.constant(&Value::Bool(false));
    let title = b.str("T");
    let family = b.font_family(
        "Sans",
        &[Face {
            source: "x",
            weight: [350, 800],
            stretch: [900, 1100],
            italic: true,
        }],
    );
    b.font_stack(&[
        (StackMemberKind::Family, Some(family)),
        (StackMemberKind::Serif, None),
    ]);
    b.keyframes("bounce", "css");
    b.sound("s", 80, 48, 2, "d");
    b.color_profile("--p", "profile", "intent");
    b.axis("mode", &["x", "y"]);
    b.icon("icon", "sf", "box", "M", "svg");
    b.locale("en", true, "fmt", &[("x", "y")]);
    let slot = b.slot("state", num, no);
    b.set_router(slot);
    b.set_locale(slot);
    b.set_format(slot);
    let route = b.route("home", "/", None, true, false);
    b.set_route_presentation(route, RoutePresentation::Sheet, "1,2");
    b.route_param(
        route,
        "q",
        true,
        RouteParamKind::Text,
        false,
        true,
        "v",
        "a,b",
    );
    b.redirect("/old", route, "p", 302);
    b.route_guard(route, yes, route, "guard");
    b.route_guard_full(
        route,
        no,
        route,
        "full",
        &[0, 13, u32::MAX],
        "pending",
        Some(slot),
    );
    b.route_split(route, 3, 2);
    b.route_split_bounds(route, 4, 3, 1, 7);
    b.route_inspector(route);
    b.route_window(route, 7);
    b.set_route_pages(route, "source", &[Value::Bool(true)]);
    b.set_route_policy(
        route,
        RenderPolicy::Build,
        ActivatePolicy::Idle,
        PaintPolicy::Boot,
    );
    let d = b.derive("d", num, yes);
    b.set_derive_body(d, no);
    let m = b.mutation("m", slot, num);
    let r = b.resource("r", "source", &[], num, Some(&Value::Bool(true)));
    b.resource("other", "source", &[no], unit, None);
    let args = b.args(&[no]);
    b.set_resource_args(r, args);
    b.set_resource_each(r, yes, no);
    b.resource_pages(r, num, yes, no, 7);
    b.set_resource_context(r, 33);
    b.set_resource_placeholder_value(r, &Value::Bool(false));
    b.set_resource_initial(r, &Value::Bool(true));
    b.set_resource_initial_args(r, &[Value::Bool(true)]);
    b.set_resource_placeholder(r, r);
    b.set_resource_reader(r, true);
    b.set_resource_transient(r);
    b.set_resource_keep(r);
    b.set_resource_gate(r, no);
    b.set_resource_mount(r, yes, no);
    let source = b.source("source", &[num], unit);
    b.module(
        source,
        ("ext", "pkg"),
        "declared",
        true,
        false,
        "req",
        "sync",
        "sub",
    );
    b.fetch(
        source,
        "GET",
        "url",
        "origin",
        &["x"],
        &[("x", "y")],
        "body",
        "doc",
        "ptr",
    );
    let action = b.action("go", &[("x", num)], &[slot], no);
    b.set_action_body(action, yes);
    b.set_mutation_then(m, action);
    b.set_mutation_mode(m, MutationMode::Queue);
    b.mutation_refreshes(m, &[r]);
    b.module_event(("ext", "pkg"), "declared", action, "raised", 9, 41);
    b.tool(
        "tool",
        "read",
        [true, false, true],
        "desc",
        action,
        [Some(d), None, Some(d)],
    );
    let t = b.timer(90, action, false);
    b.frame_timer(action);
    b.change_task(action);
    b.set_timer_wait(t, 2, 7);
    b.set_timer_tolerance(t, 9);
    b.set_timer_name(t, "tick");
    b.set_timer_gate(t, Some(no), None);
    b.set_timer_gate(t, None, Some(yes));
    b.sequence(SequencesRow {
        name: title,
        gated: true,
        gate: yes,
        keyed: false,
        key: no,
        tracks: yes,
        bpm: no,
        from: yes,
        count_in: no,
        clock: yes,
        clock_out: no,
        ended: Some(action),
    });
    let (_, arms) = b.region(RegionKind::When, None, None, 7, yes, no, 2);
    b.set_slot_init(slot, yes);
    b.set_slot_owner(slot, arms[1]);
    b.set_slot_late(slot);
    b.set_slot_persist(slot, true);
    b.set_derive_unsettled(d, Some(arms[0]));
    let surface = b.surface("app", &[("x", no)]);
    b.surface("position", &[("", no)]);
    let binding = |id| BindingsRow {
        kind: BindingKind::Prop,
        id,
        expr: yes,
        written: true,
    };
    let node = b.node(
        3,
        None,
        Some(arms[1]),
        2,
        &[binding(5)],
        &[(EventKind::Press, action, &[no])],
        Some(surface),
    );
    b.set_looks(
        node,
        &[(9, vec![binding(5)]), (4, vec![binding(6)]), (9, vec![])],
    );
    let def = b.component_def("C", arms[1], DerivesRange { start: 0, len: 1 });
    let use_id = b.component_use(
        ComponentUsesRow {
            def,
            parent: Some(node),
            arm: None,
            order: 6,
            args: ArgsRange::default(),
        },
        &[no],
    );
    b.component_def_frame(
        def,
        SlotsRange { start: 0, len: 1 },
        ActionsRange { start: 0, len: 1 },
    );
    b.component_use_frame(use_id, &[(action, &[no])], Some(arms[1]));
    b.component_slot(ComponentSlotsRow {
        def,
        parent: Some(node),
        arm: None,
        order: 4,
    });
    b.constant(&Value::list(vec![Value::some(Value::Number(1.0)), Value::Unit]));
    std::fs::write("scenario.bin", b.plan().encode()).unwrap();
}

fn presence() {
    // All-ones IDs are out of range. They still differ from an absent
    // option while a candidate is exposed and must fail at validation.
    let mut b=PlanBuilder::new(1,2);
    b.set_router(SlotsId(u32::MAX));
    let p=b.plan();
    assert_eq!(p.router,Some(SlotsId(u32::MAX)));
    let resumed=PlanBuilder::from_plan(p.clone());
    assert_eq!(resumed.plan().router,p.router);
    let first=b.finish().unwrap_err();
    assert!(matches!(first,PlanError::BadReference{table:"header",field:"router",..}));
    assert_eq!(resumed.finish().unwrap_err(),first);

    let mut b=PlanBuilder::new(1,2);
    let id=b.option(TypesId(u32::MAX));
    assert_eq!(b.option(TypesId(u32::MAX)),id);
    assert_eq!(b.plan().types[id.0 as usize].elem,Some(TypesId(u32::MAX)));
    let resumed=PlanBuilder::from_plan(b.plan().clone());
    assert_eq!(resumed.plan(),b.plan());
    let first=b.finish().unwrap_err();
    assert!(matches!(first,PlanError::BadReference{table:"types",field:"elem",..}));
    assert_eq!(resumed.finish().unwrap_err(),first);

    let mut b=PlanBuilder::new(1,2);
    let r=b.route("child","/",Some(RoutesId(u32::MAX)),true,false);
    let s=b.route("root","/home",None,false,false);
    assert_eq!(b.plan().routes[r.0 as usize].parent,Some(RoutesId(u32::MAX)));
    assert_eq!(b.plan().routes[s.0 as usize].parent,None);
    let resumed=PlanBuilder::from_plan(b.plan().clone());
    assert_eq!(resumed.plan(),b.plan());
    let first=b.finish().unwrap_err();
    assert!(matches!(first,PlanError::BadReference{table:"routes",field:"parent",..}));
    assert_eq!(resumed.finish().unwrap_err(),first);
}
