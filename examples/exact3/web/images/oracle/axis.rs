// Compile all literal and dynamic combinations through the real lowering
// and layout functions. The optional style does not set either axis.
fn axes(mut record: impl FnMut(u32, u32, &[u8], &[u8], &[u32], &str)) {
    let names = [
        "width",
        "height",
        "min-width",
        "min-height",
        "max-width",
        "max-height",
        "aspect-ratio",
    ];
    for mask in 0..512 {
        let mut source = String::from("component App:\n  state toggle = false\n  view:\n    image \"assets/axis.png\" alt=\"probe\"");
        for (i, name) in names.iter().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            let value = match (i == 6, mask & 128 != 0) {
                (true, false) => "\"1 / 1\"",
                (true, true) => "(toggle ? \"1 / 1\" : \"1 / 2\")",
                (false, true) => "(toggle ? 16 : 32)",
                (false, false) => "24",
            };
            source.push_str(&format!(" {name}={value}"));
        }
        if mask & 256 != 0 {
            source.push_str(" object-fit=\"contain\"");
        }
        source.push('\n');
        let compiled = contract::compile(&source).unwrap_or_else(|e| panic!("{source} {e:?}"));
        let mut plan = Plan::new(&compiled);
        plan.facts.asset_dims = std::rc::Rc::new([("assets/axis.png".into(), (12, 34))].into());
        let (site, node) = plan.view_nodes().find(|(_, n)| n.node_type == 2).unwrap();
        let mut rows = vec![];
        for id in node.bindings.iter() {
            let b = plan.binding(id);
            if b.kind == exact_plan::BindingKind::Prop && b.id != 1 {
                continue;
            }
            rows.extend([
                b.kind as u32,
                b.id as u32,
                exact_plan::bytecode::is_literal(&plan, plan.code(b.expr)) as u32,
            ]);
        }
        assert_eq!(
            rows.len(),
            3 * (1 + (mask & 127u32).count_ones() as usize + usize::from(mask & 256 != 0))
        );
        record(
            13,
            0,
            b"",
            b"",
            &rows,
            img_dims::auto_css(&plan, site, "img"),
        );
        record(
            13,
            1,
            b"",
            b"",
            &rows,
            &img_dims::html_attrs(&plan, site, "img"),
        );
    }
}
