#[cfg(test)]
fn publish(
    plan: &exact_plan::Plan,
    reader: &ReaderProjection,
    numbers: &NodeNumbers,
    tables: &mut Tables,
    emit_covered: bool,
) {
    use std::io::Write;
    let (p, roots, entries, routes) = inputs(plan, reader, numbers, tables);
    reference_tabs(plan, reader, numbers, tables, emit_covered);
    let mut answer = vec![0u32; p.words.len()];
    let mut bytes = Vec::new();
    for (v, _) in tables.sides.tab_bars.values() {
        answer[..7].copy_from_slice(&[
            p.at(v.node),
            v.outlet,
            v.accessory,
            v.hidden,
            v.selected_index,
            v.item_count,
            tables.sides.covered.contains_key(&u64::from(v.node)) as u32,
        ]);
    }
    let mut items: Vec<_> = tables.sides.tab_bar_items.values().collect();
    items.sort_by_key(|(item, _)| item.ordinal);
    for (v, s) in items {
        let i = p.at(v.node) as usize;
        answer[i..i + 5].copy_from_slice(&[
            p.at(v.bar),
            v.ordinal,
            v.flags,
            bytes.len() as u32,
            s.len() as u32,
        ]);
        bytes.extend_from_slice(s.as_bytes());
    }
    answer[7] = bytes.len() as u32;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("CE_TABS").unwrap())
        .unwrap();
    writeln!(
        f,
        "{}",
        serde_json::json!([p.words, p.edges, roots, entries, routes, p.pool, answer, bytes])
    )
    .unwrap();
}

#[test]
fn ce_tab_inputs() {
    use crate::failure_tests::{Host, Op};
    let source = r#"routes nav:
  tab home "/"
  tab away "/away"
  notfound
component App:
  action pick(name: string):
    nav = select(nav, name)
  view:
    main navigationKey=`${top(nav).id}`:
      for t in nav.tabs key=t.name:
        for e in t.stack key=e.id:
          column navigationKey=`${e.id}`:
            text "Body"
      row role="tablist":
        button role="tab" aria-selected=false press=pick("home"):
          image "symbol:book"
          text "  Home  "
        button role="tab" aria-selected=true press=pick("away"):
          image "symbol:heart"
          text "Away"
"#;
    for s in [
        source.to_owned(),
        source.replace("role=\"tablist\"", "role=\"tablist\" appearance=\"none\""),
        source.replace("role=\"tablist\"", "role=\"tablist\" display=\"none\""),
        source.replace("image \"symbol:book\"", "text \"Book\""),
        source.replace("role=\"tab\" aria-selected=false", "role=\"button\""),
        source.replace("aria-selected=true", "aria-selected=false disabled=true"),
    ] {
        let plan = contract::compile(&s).unwrap();
        let mut h = Host::new(&plan);
        let open = h.apply(&Op::Open("/"));
        let taken = h.apply(&Op::Present);
        assert!(taken.starts_with("taken"), "{open} {taken}");
    }
}
