// Exercise the private heading reader itself, including lowering,
// the kernel bridge and the author's missing-level case.
fn harvest_headings(out: &mut impl std::io::Write) {
    for level in 0..=6 {
        let attr = if level == 0 {
            String::new()
        } else {
            format!(" aria-level={level}")
        };
        let source = format!("component App\n  view\n    text role=\"heading\"{attr} \"Title\"\n");
        let compiled = contract::compile(&source).unwrap();
        let plan = crate::plan::Plan::new(&compiled);
        let scope = crate::expr::Scope::default();
        let mut seen = 0;
        for node in plan.nodes.iter() {
            let tag = crate::resource_heading::heading_tag(&plan, &node, &scope).unwrap();
            if let Some(name) = tag {
                writeln!(out, "tag\theading\t{level}\t0\t{}", hex(&name)).unwrap();
                seen += 1;
            }
        }
        assert_eq!(seen, 1);
    }
}
