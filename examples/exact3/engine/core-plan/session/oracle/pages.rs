mod host_changes;
include!("window.rs");

fn window_pages() {
    host_changes::cases();
    // Real data-book exchanges stay in addition to the fault-injecting
    // providers used by the reference for rollback.
    let p=contract::compile(r#"type Page = { hasFocus: bool }
component App:
  resource page = exactPage() as shape Page
  view:
    text "host"
"#).unwrap();
    let mut session=exact_core_plan::boot_selected(&p,1,Default::default(),"/",0.,
        exact_core_link::dynamic(StyleColumn::Web)).unwrap();
    let old=session.host_facts().unwrap().clone();
    let mut next=old.clone();
    next.epoch_at_zero+=1000.;
    assert!(session.update_host_facts(next.clone()).unwrap());
    assert_eq!(session.host_facts(),Some(&next));
    assert!(!session.update_host_facts(next).unwrap());
    assert!(session.update_host_facts(old.clone()).unwrap());
    assert_eq!(session.host_facts(),Some(&old));
    assert!(!session.update_terminal_surface(Default::default()).unwrap());
    use exact_core_data::host_facts::{is_host_resource, reads_window};
    use exact_plan::page::Page;
    for (trace, fields) in [
        ("window_focus", "hasFocus: bool"),
        ("window_history", "persisted: bool, restores: number"),
        ("window_visible", "visibilityState: string, onLine: bool"),
        ("window_all", "hasFocus: bool, visibilityState: string, persisted: bool, restores: number"),
        ("window_other", "onLine: bool"),
    ] {
        let source = format!("type Page = {{ {fields} }}\ncomponent App:\n  resource page = exactPage() as shape Page\n  view:\n    text \"window\"\n");
        let p = contract::compile(&source).unwrap();
        let mut s = launch(trace, &p, 0., true).unwrap();
        let rows: Vec<_> = p.resources.iter().enumerate().filter_map(|(i, r)|
            is_host_resource(p.str(r.source)).then_some(i)).collect();
        let (text, ends) = window_schema(&p, &rows);
        assert!(s.host_facts().is_some(), "{trace} missing host book");
        if let Some(first) = s.take_revision() { s.acknowledge(first.epoch).unwrap(); }
        for bits in [0, 2, 16, 16, 17, 1, 1024, 1024 | 1<<16, 0xffff_0000, 0xffff_0002, 0, 128] {
            let previous = s.host_facts().unwrap().window_page;
            let old = previous.unwrap_or_default();
            let next = Page::from_bits(bits);
            let mut answer = vec![0, 0];
            answer.extend(rows.iter().enumerate().filter_map(|(pos, &index)|
                reads_window(&p, &p.resources[index], Some((old, next))).then_some(pos as u64)));
            answer[1] = (answer.len()-2) as u64;
            let changed = s.set_window_page(next).unwrap();
            assert_eq!(changed, answer[1] > 0);
            let expected = if changed { Some(next) } else { previous };
            assert_eq!(s.host_facts().unwrap().window_page, expected);
            record_bytes(trace, 73, &text, &ends, &[old.bits().into(), next.bits().into(), 0], 0, &answer);
            if let Some(update) = s.take_revision() { s.acknowledge(update.epoch).unwrap(); }
        }
    }
}

fn terminal_refreshes() {
    let source = r#"type Page = { hasFocus: bool }
component App:
  resource page = exactPage() as shape Page
  resource a = left() as shape number
  resource b = right() as shape number
  view:
    column:
      text a.toString()
      text b.toString()
"#;
    let p = contract::compile(source).unwrap();
    let trace = "terminal_refreshes";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let rev = s.take_revision().unwrap();
    s.acknowledge(rev.epoch).unwrap();
    let mut calls = s.take_calls();
    assert_eq!(calls.len(), 2);
    for sources in [&["exactPage"][..], &["missing"], &["left"], &["right","right","exactPage"],
                    &["right","left"], &["Left",""], &["", "🐾", "left"], &[]] {
        for call in calls.drain(..) {
            s.settle_work(call.capability, Some(Value::Number(1.))).unwrap();
            if let Some(rev) = s.take_revision() { s.acknowledge(rev.epoch).unwrap(); }
        }
        let changed = s.refresh_terminal_sources(sources).unwrap();
        if let Some(rev) = s.take_revision() { s.acknowledge(rev.epoch).unwrap(); }
        calls = s.take_calls();
        let mut count = 0;
        for row in &p.resources {
            let name = p.str(row.source);
            let mut text = name.to_string();
            let ends = sources.iter().map(|v| { text.push_str(v); text.len() as u64 }).collect::<Vec<_>>();
            let selected = !exact_plan::runner_owned_source(name) && (sources.is_empty() || sources.contains(&name));
            count += selected as usize;
            record(trace, 74, &text, &ends, &[name.len() as u64, 1], 0, &[selected as u64]);
        }
        assert_eq!(changed, count != 0);
        assert_eq!(calls.len(), count);
    }
}
