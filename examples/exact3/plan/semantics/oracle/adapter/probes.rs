// Extra differential calls on both Rust and the scratch adapter.
use exact_plan::{asm::Asm, builder::PlanBuilder, *};
fn round_trips() {
    for surface in ["", "gui", "terminal", "other"] {
        let mut p = sample();
        p.app_id = "app-🪴".into();
        p.surface = surface.into();
        p.strings.push("β");
        let expected = p.encode();
        let plan = p.redecode().unwrap();
        assert_eq!(plan, p);
        assert!(!plan.nodes.is_lent() && !plan.bindings.is_lent());
        assert!(matches!(plan.data, std::borrow::Cow::Owned(_)));
        assert!(matches!(plan.code, std::borrow::Cow::Owned(_)));
        p.strings.set(0, "replaced");
        p.code.to_mut().clear();
        p.data.to_mut().clear();
        drop(p);
        assert_eq!(plan.encode(), expected);
        assert_eq!(plan.redecode().unwrap(), plan);
        println!("owned {surface} {}", expected.len());
    }
    for field in 0..4 {
        let reference = sample();
        let mut p = reference.clone();
        match field {
            0 => p.router = Some(SlotsId(u32::MAX)),
            1 => p.locale = Some(SlotsId(u32::MAX)),
            2 => p.format = Some(SlotsId(u32::MAX)),
            _ => p.snapshot_refresh = Some(SourcesId(u32::MAX)),
        }
        assert!(p.with_design(&reference).is_none());
        assert!(p.with_design(&p).is_some());
        println!("present max {:?}", p.redecode().unwrap_err());
        p.app_id = "abc".into();
        p.router = Some(SlotsId(0));
        p.surface = "terminal".into();
        p.snapshot_entry = "key".into();
        println!("precedence {:?}", p.redecode().unwrap_err());
    }
    for change in [
        (|p: &mut Plan| p.snapshot_entry = "entry".into()) as fn(&mut Plan),
        |p| p.slots[0].ty = TypesId(u32::MAX),
        |p| p.router = Some(SlotsId(123456)),
        |p| p.snapshot_refresh = Some(SourcesId(123456)),
        |p| p.timers[0].interval_ms = 0,
        |p| p.derives[0].body.offset = u32::MAX,
        |p| p.code.to_mut()[p.derives[0].body.offset as usize] = 255,
        |p| p.code.to_mut()[p.derives[0].body.offset as usize + 1] = 254,
    ] {
        let mut p = sample();
        change(&mut p);
        println!("reject {:?}", p.redecode().err());
    }
}
fn owned_design() {
    let build = |words: [&str; 2], colour: &str, slices: &[&str]| {
        let mut b = PlanBuilder::new(0, 0);
        for word in words {
            b.str(word);
        }
        let string = b.primitive(TypeKind::String);
        let code = b.constant(&Value::str("#112233"));
        b.derive("label", string, code);
        b.theme_token("ink", "", colour, 0, slices);
        b.finish().unwrap()
    };
    let a = build(["label", "#112233"], "#112233", &["#112233", "#112233"]);
    let b = build(["#112233", "label"], "#224466", &["#224466", "#6688aa"]);
    let std::borrow::Cow::Owned(live) = a.with_design(&b).unwrap() else {
        panic!("changed bytecode must keep a separate program");
    };
    let code = a.code.to_vec();
    drop(a);
    drop(b);
    assert_eq!(&*live.code, &code);
    assert_eq!(live.str(live.theme[0].value), "#224466");
    assert_eq!(live.str(live.theme_slices[1].value), "#6688aa");
    println!("{:?}", live.encode());
}
// Same compact, reproducible sequences in the stock and imported builds.
// Compare the full visible row and string results, including duplicate keys.
fn shared_edits(base: &Plan) {
    let words = ["", "x", "q r", "界", "ν", "🪴", "a\0b", "pkg"];
    for seed in 0..128usize {
        let mut p = base.clone();
        p.modules.push(base.modules[0].clone());
        p.tools.push(base.tools[0].clone());
        let mut state = seed as u32 + 1;
        let mut pick = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            words[(state >> 29) as usize]
        };
        let key = pick();
        let tag = pick();
        for j in 0..3usize {
            let binds = [pick(), pick(), pick()];
            let mask = [0, 1, 32768, 65535][(seed + j) % 4];
            p.add_hatch(pick(), mask);
            p.add_view(
                tag,
                (key, pick()),
                j % 2 == 0,
                &binds[..(seed + j) % 4],
                pick(),
            );
            p.set_module_substitute((seed + j) % 2, pick());
            p.set_tool_face((seed + j + 1) % 2, pick());
        }
        println!(
            "projection {seed} {:?}",
            (
                &p.strings,
                &p.hatches,
                &p.views,
                &p.modules,
                &p.tools,
                p.view_named(tag),
                p.package_extensions()
            )
        );
    }
}
fn main() {
    owned_design();
    let mut lent = sample().redecode().unwrap();
    let prefix = lent.strings.identity();
    lent.add_hatch("🪴-published", 65535);
    lent.add_view("🪴-view", ("v", "pkg"), true, &["x", "β"], "agent");
    assert_eq!(prefix, lent.strings.identity());
    assert_eq!(lent.str(lent.hatches.last().unwrap().word), "🪴-published");
    assert_eq!(lent.str(lent.view_named("🪴-view").unwrap().binds), "x β");
    println!("{:?}", lent.package_extensions());
    round_trips();
    let mut chain = PlanBuilder::new(0, 0);
    for n in 1..=257 {
        chain.node(0, None, None, 0, &[], &[], None);
        if n >= 256 {
            let mut reversed = chain.plan().clone();
            for (i, node) in reversed.nodes.to_mut().iter_mut().enumerate() {
                node.parent = (i+1 < n).then_some(NodesId(i as u32 + 1));
            }
            println!("reverse {n} {:?}", reversed.validate_semantics());
        }
    }
    let mut wide = PlanBuilder::new(0, 0).finish().unwrap();
    let stack = wide.stacks[0].clone();
    for count in [65_535, 65_536, 65_537] {
        wide.stacks.resize(count, stack.clone());
        println!("stacks {count} {:?}", wide.validate_semantics());
    }
    for e in error_cases() {
        println!("{e} | {e:?}");
    }
    let mut icons = PlanBuilder::new(0, 0);
    icons.icon("coffee", "cup", "0 0 1 1", "M0 0", "svg");
    let path = icons.plan().icons[0].path;
    println!("{path:?} {}", icons.plan().str(path.raw_for_icon()));
    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::String);
    let s = b.str("exact:event:open");
    let mut body = Asm::new();
    body.str(s);
    let expr = b.code(body);
    b.resource("abc", "query", &[expr], ty, None);
    let f = b.str("api");
    let one = b.str("one");
    let two = b.str("two");
    let input = b.str("0,01,+2,-2, ,4294967295,4294967296,,4");
    let mut p = b.finish().unwrap();
    println!("{:?}", p.redecode().is_ok());
    println!(
        "{:?}",
        (
            ResourceSource::unscoped("exactPage").host_owned(),
            ResourceSource::unscoped("custom").host_owned(),
            p.is_component_region(RegionsId(0)),
            p.component_action_prop(ActionsId(0)),
            p.component_prop(0),
            p.def_frame(ComponentDefsId(0)).is_none(),
            p.use_frame(ComponentUsesId(0)).is_none()
        )
    );
    let mut frames = p.clone();
    frames.component_def_frames.push(ComponentDefFramesRow {
        def: ComponentDefsId(1),
        slots: SlotsRange { start: 0, len: 0 },
        action_props: ActionsRange { start: 0, len: 0 },
    });
    frames.component_use_frames.push(ComponentUseFramesRow {
        use_id: ComponentUsesId(1),
        action_args: ComponentUseActionsRange { start: 0, len: 0 },
        slot_arm: None,
    });
    for id in [0, 1] {
        println!("{:?}", (frames.def_frame(ComponentDefsId(id)), frames.use_frame(ComponentUsesId(id))));
    }
    let mut pages = PlanBuilder::new(0, 0);
    let cursor = pages.primitive(TypeKind::String);
    let item = pages.option(cursor);
    let list = pages.list_with_maximum(item, core::num::NonZeroU32::new(3));
    let next = pages.constant(&Value::Unit);
    let rid = pages.resource("page", "feed", &[], list, None);
    let key = pages.constant(&Value::list(vec![]));
    pages.resource_pages(rid, cursor, key, next, 3);
    let page = pages.plan();
    println!(
        "{:?}",
        (
            page.pagination(rid),
            page.pagination(ResourcesId(1)),
            page.persistable(cursor),
            page.persistable(list),
            page.list_maximum(list),
            page.list_length_violation(list, 3),
            page.list_length_violation(list, 1usize << 32)
        )
    );
    let mut m = PlanBuilder::new(0, 0);
    let number = m.primitive(TypeKind::Number);
    let optional = m.option(number);
    let unit = m.constant(&Value::Unit);
    let slot = m.slot("target", optional, unit);
    m.mutation("set", slot, number);
    let mut candidate = m.plan().clone();
    for ty in [optional, number] {
        candidate.slots[0].ty = ty;
        println!("{:?}", candidate.validate_mutation_slot(MutationsId(0)));
    }
    let mut theme = PlanBuilder::new(1, 1);
    theme.theme_entry("ink", "", "red");
    let before = theme.finish().unwrap();
    let mut next = before.clone();
    next.strings.set(before.theme[0].value.0 as usize, "blue");
    println!(
        "{:?}",
        before
            .with_design(&next)
            .map(|p| p.str(p.theme[0].value).to_owned())
    );
    for variant in [
        ResourceSource::Runner,
        ResourceSource::Account,
        ResourceSource::Ordinary,
        ResourceSource::CredentialedFetch,
        ResourceSource::AccountDependent { host_owned: false },
        ResourceSource::AccountDependent { host_owned: true },
    ] {
        println!("{:?}", (variant.host_owned(), variant.account_scoped()));
    }
    println!("{:?}", p.handles_hatch("new", "ios"));
    p.add_hatch("new", 5);
    p.add_hatch("new", 8);
    for word in ["new", "old"] {
        for platform in ["ios", "web", "android", "unknown"] {
            println!("{}", p.handles_hatch(word, platform));
        }
    }
    p.add_view("tag", ("a", "pkg"), true, &["x", "y"], "agent");
    p.add_view("tag", ("a", "two"), false, &[], "");
    p.add_view("z", ("b", "pkg"), false, &["", "a"], "agent");
    println!(
        "{:?}",
        (
            &p.hatches,
            &p.views,
            p.view_named("tag"),
            p.view_named("x"),
            p.package_extensions()
        )
    );
    p.sources.push(SourcesRow {
        name: f,
        params: SourceParamsRange { start: 0, len: 0 },
        ty,
    });
    let range = FetchPartsRange { start: 0, len: 1 };
    p.fetch_parts.push(FetchPartsRow {
        name: one,
        value: two,
    });
    p.fetches.push(FetchesRow {
        source: SourcesId(0),
        method: one,
        url: one,
        origin: one,
        params: range,
        headers: range,
        body: one,
        document: one,
        pointer: one,
    });
    p.modules.push(ModulesRow {
        source: SourcesId(0),
        extension: one,
        package: two,
        declared: one,
        send: true,
        live: false,
        request: one,
        sync: one,
        substitute: one,
    });
    p.set_module_substitute(0, "sub");
    p.tools.push(ToolsRow {
        name: one,
        consequence: two,
        additive: false,
        idempotent: false,
        closed: false,
        description: one,
        action: ActionsId(0),
        returns: None,
        fails: None,
        available: None,
        face: one,
    });
    p.set_tool_face(0, "{}");
    shared_edits(&p);
    println!(
        "{:?}",
        (
            p.module_named("api"),
            p.module_named("x"),
            p.fetch_named("api"),
            p.fetch_named("x"),
            p.fetch_parts(range).collect::<Vec<_>>(),
            &p.tools,
            p.package_extensions()
        )
    );
    let handler = HandlersRow {
        event: EventKind::Message,
        action: ActionsId(0),
        args: ArgsRange { start: 0, len: 1 },
    };
    println!("{:?}", p.view_event_name(&handler));
    p.route_guards.push(RouteGuardsRow {
        route: RoutesId(0),
        predicate: expr,
        redirect_to: RoutesId(0),
        slot_name: one,
        resources: input,
        pending_component: one,
        hold_slot: Some(SlotsId(3)),
    });
    println!(
        "{:?}",
        (
            p.route_guard_resources(&p.route_guards[0]),
            p.route_hold_slot()
        )
    );
    println!("{:?}", p.resource_each(&p.resources[0]));
    p.args.push(ArgsRow { expr });
    p.resources[0].each = ArgsRange { start: 0, len: 2 };
    println!("{:?}", p.resource_each(&p.resources[0]));
    let mut b = PlanBuilder::from_plan(p);
    let route = b.route("home", "/", None, false, false);
    let mut q = b.plan().clone();
    q.routes[route.0 as usize].pages = StrId(u32::try_from(q.strings.len()).unwrap());
    q.strings.push(STATIC_PAGES);
    for v in [
        Value::list(vec![]),
        Value::list(vec![Value::str("ab"), Value::str("🇨🇦xxabcdefghijklmnop")]),
        Value::list(vec![Value::Number(1.)]),
    ] {
        let raw = v.to_bytes();
        q.routes[route.0 as usize].pages_args = Bytes {
            offset: 0,
            len: u32::try_from(raw.len()).unwrap(),
        };
        q.data = raw.into();
        println!("{:?}", q.route_static_pages(&q.routes[route.0 as usize]));
    }
    println!("{:?}", q.strings);
    q.data = std::borrow::Cow::Owned(b"12345".to_vec());
    q.resources[0].initial = Bytes { offset: 0, len: 3 };
    q.resources[0].placeholder_value = Bytes { offset: 1, len: 3 };
    q.routes[0].pages_args = Bytes { offset: 0, len: 3 };
    let clean = q.without_compiled_values();
    println!("{:?}", (&clean.data, &clean.resources, &clean.routes));
    for s in [ResourceSource::Runner, ResourceSource::CredentialedFetch] {
        q.clear_account_initials(&[s]);
        println!("{:?}", (&q.data, &q.resources, &q.routes));
    }
}
