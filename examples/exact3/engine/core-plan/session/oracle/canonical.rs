fn canonical_cases(empty: &Plan, stateful: &Plan) {
    let route = contract::compile(include_str!("route.contract")).unwrap();
    let mixed = contract::compile(
        r#"component App:
  state n = -7.25
  state label = "🌿"
  state on = true
  state items = ["a", "two", "three"]
  view:
    text label
"#,
    )
    .unwrap();
    for (name, p) in [
        ("plain", empty),
        ("state", stateful),
        ("mixed", &mixed),
        ("router", &route),
    ] {
        let trace = format!("canonical_{name}");
        let mut s = launch(&trace, p, 0.25, true).unwrap();
        advance(&trace, &mut s, 11.5);
        canonical_sample(&trace, p, &s, 0.25, &[], 8);
    }
    let trace = "canonical_deep";
    let p = contract::compile(
        r#"routes nav
  tab home "/"
    post "/p/:id"
  tab settings "/settings"

component App
  view
    text "home"
"#,
    )
    .unwrap();
    let s = launch_at(trace, &p, 16., true, "/p/73#note").unwrap();
    let (routes, value) = s.route().unwrap();
    let router = routes.router(value).unwrap();
    assert_eq!(router.tabs.len(), 2);
    assert_eq!(router.tabs[0].stack.len(), 2);
    assert!(!router.tabs[0].stack[1].fragment.is_empty());
    canonical_sample(trace, &p, &s, 16., &[], 16);
    scene_cases();
}

fn canonical_sample(
    trace: &str,
    p: &Plan,
    s: &Session,
    settled: f64,
    timers: &[u64],
    options_count: u64,
) {
    use exact_core_plan::CanonicalPlanOptions;
    let size = 16
        + s.open_modals()
            .unwrap_or_default()
            .iter()
            .map(|m| m.len() + 8)
            .sum::<usize>()
        + timers.len() / 2
        + timers.chunks_exact(2).filter(|t| t[0] != 0).count() * 8;
    let mut bytes = Vec::new();
    let mut ends = Vec::new();
    let router = p.router.map_or(0, |id| id.0 as u64 + 1);
    let mounted = s.open_modals().is_some();
    if mounted {
        for i in 0..p.slots.len() {
            if i as u64 + 1 != router {
                bytes.extend_from_slice(&s.slot(SlotsId(i as u32)).unwrap().to_bytes());
            }
            ends.push(bytes.len() as u64);
        }
    }
    let roots = if trace.starts_with("scene_") {
        let first = s.reader().node_at(0).unwrap().id;
        vec![
            first,
            SlotId {
                generation: first.generation + 1,
                ..first
            },
            first,
        ]
    } else {
        Vec::new()
    };
    for flags in 0..options_count {
        let options = CanonicalPlanOptions {
            include_raw_epoch_seed: flags & 8 != 0,
            force_opaque_seed: flags & 1 != 0,
            omit_first_slot_seed: flags & 2 != 0,
            quadratic_rescan_seed: flags & 4 != 0,
            ..Default::default()
        };
        let mut out = vec![0xaa, 0xfe];
        let mut opaque = Vec::new();
        let mut violations = Vec::new();
        let mut work = 19;
        let (visits, tickets) = s.canonical_encode(
            &roots,
            options,
            &mut out,
            &mut opaque,
            &mut violations,
            &mut work,
        );
        assert!(tickets.is_empty() && violations.is_empty());
        assert_eq!(out[..2], [0xaa, 0xfe]);
        if !opaque.is_empty() {
            assert_eq!(opaque, ["Core.seed_opaque"]);
        }
        let mut prefix = 13;
        if mounted {
            prefix += 16;
            for (i, &end) in ends.iter().enumerate() {
                let start = if i == 0 { 0 } else { ends[i - 1] };
                if i as u64 + 1 != router && !(options.omit_first_slot_seed && i == 0) {
                    prefix += 12 + (end - start) as usize;
                }
            }
        }
        if !roots.is_empty() {
            let at = 2 + prefix + if mounted { 2 + size } else { 0 };
            let visited = scene_trace(trace, s, &roots, &out[at..]);
            work -= visited;
            out.truncate(at);
        }
        if router == 0 {
            assert_eq!(out.len(), 2 + prefix + if mounted { 2 + size } else { 0 });
        }
        if mounted {
            canonical_router(
                trace,
                s,
                options.include_raw_epoch_seed,
                &visits,
                &out[2 + prefix..out.len() - size - 1],
            );
            canonical_tail_pages(trace, timers, &out[out.len() - size..]);
        }
        for (page, chunk) in out[2..2 + prefix].chunks(56).enumerate() {
            let mut answer = vec![prefix as u64, (work - 19) as u64, opaque.len() as u64];
            for b in chunk.chunks(8) {
                let mut word = [0; 8];
                word[..b.len()].copy_from_slice(b);
                answer.push(u64::from_le_bytes(word));
            }
            record_bytes(
                trace,
                58,
                &bytes,
                &ends,
                &[page as u64 * 56, settled.to_bits(), flags & 7, router],
                0,
                &answer,
            );
        }
    }
}

fn canonical_tail(trace: &str, p: &Plan, s: &mut Session, armed: &[(usize, f64)]) {
    let mut timers = vec![0; p.timers.len() * 2];
    for &(i, deadline) in armed {
        timers[i * 2] = 1;
        timers[i * 2 + 1] = deadline.to_bits();
    }
    for id in ["", "01234567", "a\0🌿".repeat(17).as_str(), "01234567"] {
        s.open_modal(id);
        record(trace, 6, id, &[], &[], 0, &[]);
    }
    canonical_sample(trace, p, s, 1024.5, &timers, 1);
}

fn canonical_tail_pages(trace: &str, timers: &[u64], bytes: &[u8]) {
    for (page, chunk) in bytes.chunks(56).enumerate() {
        let mut answer = vec![bytes.len() as u64, 0, 0];
        for b in chunk.chunks(8) {
            let mut word = [0; 8];
            word[..b.len()].copy_from_slice(b);
            answer.push(u64::from_le_bytes(word));
        }
        record(trace, 59, "", timers, &[page as u64 * 56], 0, &answer);
    }
}

fn canonical_router(
    trace: &str,
    s: &Session,
    raw: bool,
    visits: &std::collections::BTreeMap<u64, u64>,
    out: &[u8],
) {
    let mut text = Vec::new();
    let mut facts = Vec::new();
    if let Some(router) = s.route().and_then(|(routes, value)| routes.router(value)) {
        facts.extend([
            router.next,
            router.tab.len() as u64,
            router.tabs.len() as u64,
        ]);
        text.extend_from_slice(router.tab.as_bytes());
        for tab in router.tabs {
            facts.extend([tab.name.len() as u64, tab.stack.len() as u64]);
            text.extend_from_slice(tab.name.as_bytes());
            for entry in tab.stack {
                facts.extend([
                    entry.id,
                    entry.url.len() as u64,
                    entry.fragment.len() as u64,
                ]);
                text.extend_from_slice(entry.url.as_bytes());
                text.extend_from_slice(entry.fragment.as_bytes());
            }
        }
    }
    let mut ids = vec![0; visits.len()];
    for (&id, &rank) in visits {
        ids[rank as usize] = id;
    }
    for (page, chunk) in out.chunks(56).enumerate() {
        let mut answer = vec![out.len() as u64, ids.len() as u64, 0];
        for b in chunk.chunks(8) {
            let mut word = [0; 8];
            word[..b.len()].copy_from_slice(b);
            answer.push(u64::from_le_bytes(word));
        }
        record_bytes(
            trace,
            60,
            &text,
            &facts,
            &[page as u64 * 56, raw as u64, 0],
            0,
            &answer,
        );
    }
    for (page, chunk) in ids.chunks(7).enumerate() {
        let mut answer = vec![out.len() as u64, ids.len() as u64, 0];
        answer.extend_from_slice(chunk);
        record_bytes(
            trace,
            60,
            &text,
            &facts,
            &[page as u64 * 7, raw as u64, 1],
            0,
            &answer,
        );
    }
}

fn scene_cases() {
    for (trace, contract) in [
        (
            "scene_repeated",
            include_str!(concat!(
                env!("RUST_TREE"),
                "/engine/core-plan/tests/fixtures/each.contract"
            )),
        ),
        (
            "scene_flat",
            include_str!(concat!(env!("RUST_TREE"), "/apps/hello/app.contract")),
        ),
        (
            "scene_nested",
            r#"component App:
  view:
    column:
      text "🌿"
      column:
        text "first"
        text "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 longer than one page"
      text ""
"#,
        ),
    ] {
        let p = contract::compile(contract).unwrap();
        let s = launch(trace, &p, 2., true).unwrap();
        canonical_sample(trace, &p, &s, 2., &[], 1);
    }
}

fn scene_trace(trace: &str, s: &Session, roots: &[SlotId], mut encoded: &[u8]) -> usize {
    let reader = s.reader();
    let pack = |id: &SlotId| (id.generation as u64) << 32 | id.slot as u64;
    let ids = |slots: &[SlotId]| slots.iter().map(pack).collect::<Vec<_>>();
    let mut stack: Vec<_> = roots.iter().copied().rev().collect();
    record(
        trace,
        61,
        "",
        &ids(roots),
        &[],
        0,
        &[1, pack(stack.last().unwrap()), 0],
    );
    let mut visited = 0;
    while let Some(id) = stack.pop() {
        let order = reader.child_order(id);
        let children: Vec<_> = (0..order.len()).filter_map(|i| order.get(i)).collect();
        stack.extend(children.iter().rev().copied());
        let site = s.node_site(id).map_or(0, |node| node.0 as u64 + 1);
        let text = reader
            .get(id)
            .and_then(|row| row.text.try_string().ok())
            .unwrap_or_default();
        let size = 9 + if text.is_empty() { 0 } else { 8 + text.len() };
        for (page, chunk) in encoded[..size].chunks(56).enumerate() {
            let peek = (page + 1) * 56 < size;
            let next = if peek { Some(&id) } else { stack.last() };
            let mut answer = vec![
                next.is_some() as u64 + 2 * (!peek as u64),
                next.map_or(0, pack),
                size as u64,
            ];
            for b in chunk.chunks(8) {
                let mut word = [0; 8];
                word[..b.len()].copy_from_slice(b);
                answer.push(u64::from_le_bytes(word));
            }
            record(
                trace,
                62,
                &text,
                &ids(&children),
                &[pack(&id), site, page as u64 * 56, peek as u64],
                0,
                &answer,
            );
        }
        encoded = &encoded[size..];
        visited += 1;
    }
    assert!(encoded.is_empty());
    assert!(visited >= roots.len());
    visited
}
