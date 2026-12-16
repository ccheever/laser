pub(super) fn cases(cwd: &Path, case: &str) {
    use exact_plan::{BindingsId, HandlersId, NodesId, ResourcesId, StrId};
    use serde_json::json;
    let contract::PortCompiled::Ordinary(plan, map) = contract::CompileSession::new()
        .compile_path_ported(&cwd.join("app.contract"))
        .unwrap() else { panic!("expected an ordinary plan") };
    let ctx = AdmissionContext {
        plan: &plan,
        map: &map,
        cwd,
        target: "app.contract",
        host: "ios",
    };
    if let Ok(task) = std::env::var("XCLI_TIMING") {
        if task != case {
            return;
        }
        let empty = BTreeSet::new();
        let key = match case {
            "bindings" => "style.field_sizing",
            "svg" => "regions.container",
            "commands" => "command.copyText",
            "locale" => "table.texts",
            _ => "handlers.event.press",
        };
        let start = std::time::Instant::now();
        let mut n = 0;
        for _ in 0..512 {
            let ranges = refusal_ranges(
                std::hint::black_box(&ctx),
                Some(std::hint::black_box(key)),
                &empty,
            );
            n += std::hint::black_box(ranges).len();
        }
        assert_ne!(n, 0);
        println!("{} {}", start.elapsed().as_nanos(), n);
        return;
    }
    let output = |label: &str,
                  ctx: &AdmissionContext<'_>,
                  key: Option<&str>,
                  sites: BTreeSet<AdmissionSite>| {
        let rows = refusal_ranges(ctx, key, &sites);
        println!("{}", json!([case, label, ctx.host, key, rows]));
    };
    let keys: &[&str] = match case {
        "bindings" => &[
            "value.style.field_sizing",
            "style.control_size",
            "style.none",
            "value.prop.wakelock",
            "prop.OrientationLock",
            "host.ios.node.0.style.wakelock",
            "host.ios.node.1.style.field_sizing",
            "host.ios.node.0.style.field_sizing",
            "host.ios.node.+44.style.bad",
            "node.TExt",
            "node.unknown",
            "handlers.event.notFound",
            "table.tools",
            "?",
        ],
        "svg" => &[
            "regions.container",
            "node.SVG",
            "node.circle",
            "handlers.event.press",
            "regions.unknown",
        ],
        "commands" => &[
            "command.copyText",
            "command.no",
            "handlers.event.PrEss",
            "node.BUTTON",
            "table.texts",
        ],
        "locale" => &[
            "stdlib.t",
            "table.texts",
            "table.locales",
            "header.locale",
            "node.text",
        ],
        _ => &[
            "command.copyText",
            "command.copy",
            "command.writeText",
            "command.readText",
            "handlers.event.press",
            "node.button",
        ],
    };
    for key in keys {
        output("key", &ctx, Some(key), BTreeSet::new())
    }
    output("absent", &ctx, None, BTreeSet::new());
    if case == "commands" || case == "modules" {
        let preview = AdmissionContext {
            host: "preview",
            ..ctx
        };
        output(
            "preview",
            &preview,
            Some("command.copyText"),
            BTreeSet::new(),
        );
    }
    let mut all = BTreeSet::new();
    let mut add = |label: &str, id: AdmissionSite| {
        output(label, &ctx, Some("table.texts"), [id.clone()].into());
        all.insert(id);
    };
    for (i, n) in plan.nodes.iter().enumerate() {
        let node = NodesId(i as u32);
        add("node", AdmissionSite::Node(node));
        for h in n.handlers.iter() {
            add("handler", AdmissionSite::Handler(node, h));
        }
        for b in n.bindings.iter() {
            add("binding", AdmissionSite::Binding(b));
            add("specific", AdmissionSite::NodeBinding(node, b));
        }
    }
    for i in 0..plan.resources.len() {
        add("resource", AdmissionSite::Resource(ResourcesId(i as u32)));
    }
    for (i, s) in plan.strings.iter().enumerate() {
        if ["copyText", "copy", "writeText", "readText", "status"].contains(&s.as_ref()) {
            add("source", AdmissionSite::ModuleSource(StrId(i as u32)));
            add("send", AdmissionSite::Send(StrId(i as u32)));
        }
    }
    if !plan.handlers.is_empty() {
        add(
            "fallback",
            AdmissionSite::Handler(NodesId(0), HandlersId(0)),
        );
    }
    output("union", &ctx, None, all);
    let missing = [
        ("node.text".into(), 2),
        ("regions.container".into(), 3),
        ("table.texts".into(), usize::MAX),
    ]
    .into();
    #[cfg(typed)]
    let sets = {
        let mut s=Sites::new();
        s.add("absent",None);
        s.add("node.text",None);
        s.add("table.texts",Some(AdmissionSite::Node(NodesId(0))));
        s
    };
    #[cfg(not(typed))]
    let sets = Sites::from([
        ("absent".into(), BTreeSet::new()),
        ("node.text".into(), BTreeSet::new()),
        (
            "table.texts".into(),
            [AdmissionSite::Node(NodesId(0))].into(),
        ),
    ]);
    let mut errors = 17;
    let mut findings = Vec::new();
    let mut lines = Vec::new();
    push_admission_missing(
        &ctx,
        &missing,
        &sets,
        |_| None,
        &mut findings,
        &mut lines,
        &mut errors,
    );
    println!("{}", json!([case, "missing", errors, findings, lines]));
}
