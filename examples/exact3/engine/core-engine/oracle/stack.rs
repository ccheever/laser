extern crate alloc;
use exact_core_plan::{Site, StyleColumn};
use exact_scene::{Item, Node, PaintOrder, Side, Tables};
use serde_json::json;

mod absent;
mod stacking;

fn main() {
    stacking::read_requests();
    // Exercise both opacity fixtures and the two retained-map sizes in work_tests.
    let label = include_str!("../tests/fixtures/opacity-label.contract");
    let extra = "      view opacity=(dim ? 0.75 : 1) width=32 height=1\n";
    for source in [
        include_str!("../tests/fixtures/opacity-only.contract").to_owned(),
        label.to_owned(),
        label.to_owned() + &extra.repeat(8),
        label.to_owned() + &extra.repeat(64),
    ] {
        let p = contract::compile(&source).unwrap();
        let s = exact_core_link::boot(&p, 7, Default::default(), StyleColumn::Web).unwrap();
        let core = s.style_reader();
        let row = core.reader().node_at(0).unwrap();
        for (i, node) in p.nodes.iter().enumerate() {
            let site = Site::with_styles(&p, exact_plan::NodesId(i as u32), None, None);
            let bindings: Vec<_> = node
                .bindings
                .iter()
                .map(|id| {
                    let b = p.binding(id);
                    json!([
                        b.kind == exact_plan::BindingKind::Style,
                        b.id,
                        p.code(b.expr)
                    ])
                })
                .collect();
            println!(
                "{}",
                json!(["bindings", i, bindings, stacking::can_change(&p, site)])
            );
            let input = absent::Inputs::read(&core, &row, site, false);
            let mut off = absent::Stacking::default();
            let mut tables = Tables::default();
            off.visit(7, input);
            off.publish(&mut tables, &core);
            let mut held = absent::Retained::new(&());
            held.insert(row.id, input);
            let found = held.get(&row.id).is_some();
            held.remove(&row.id);
            if i == 0 {
                println!(
                    "{}",
                    json!([
                        "absent",
                        absent::can_change(&p, site),
                        input.has_effect(),
                        tables.items.len(),
                        found,
                        held.is_empty()
                    ])
                );
            }
        }
        let site = Site::with_styles(&p, exact_plan::NodesId(0), None, None);
        for button in [true, false] {
            stacking::observation(&core, &row, site, button);
        }
    }

    let p = contract::compile(include_str!("../tests/fixtures/opacity-only.contract")).unwrap();
    let s = exact_core_link::boot(&p, 7, Default::default(), StyleColumn::Web).unwrap();
    let core = s.style_reader();
    stacking::retained();
    let mut seed = 0xe7a2c153u32;
    for _ in 0..32 {
        let mut tree = stacking::Stacking::default();
        let mut tables = Tables::default();
        let mut visits = Vec::new();
        // Preorder with two depths of sibling leaks, and non-contiguous numbers.
        for (node, children) in [
            (8, vec![7, 42, 0, 100]),
            (7, vec![5, 6]),
            (5, vec![]),
            (6, vec![]),
            (42, vec![3]),
            (3, vec![]),
            (0, vec![]),
            (100, vec![]),
        ] {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let bits = stacking::visit(&mut tree, node, seed);
            visits.push(json!([node, bits, children]));
            tables.items.push(Item {
                node: Node {
                    node,
                    ..Default::default()
                },
                children,
            });
        }
        let start = core.table_work().read().entries_compared;
        tree.publish(&mut tables, &core);
        let charge = core.table_work().read().entries_compared - start;
        let output: Vec<_> = PaintOrder::of(&tables.sides)
            .values()
            .map(|(r, _)| json!([r.node, r.rank, r.isolated, r.policy]))
            .collect();
        println!("{}", json!(["tree", visits, output, charge]));
    }
    assert_eq!(exact_core_engine::inset_rgba(0, true), 0x54545400);

    let mut cases: Vec<String> = [
        r#"view position="relative" z-index=5"#,
        r#"view position="relative" z-index=-3"#,
        r#"view position="relative" z-index=0"#,
        r#"view z-index=10"#,
        r#"view scale=0.5"#,
        r#"view translate="0 12px""#,
        r#"view opacity=1"#,
        r#"view position="sticky" top=8"#,
        r#"view display="grid""#,
        r#"image "symbol:sf/map.fill""#,
        r##"image "plain" -exact-tint-color="#f00""##,
        r#"image "plain""#,
        r#"column id="menu" popover="auto" role="menu""#,
        r#"dialog id="dialog""#,
        r#"view backgroundMaterial="none""#,
        r#"canvas"#,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for material in exact_schema::MATERIALS {
        cases.push(format!("view backgroundMaterial=\"{material}\""));
    }
    for body in cases {
        let p = contract::compile(&format!("component App:\n  view:\n    {body}\n"))
            .unwrap_or_else(|e| panic!("{body}: {e:?}"));
        let s = exact_core_link::boot(&p, 7, Default::default(), StyleColumn::Web).unwrap();
        let core = s.style_reader();
        let row = core.reader().node_at(0).unwrap();
        let site = Site::with_styles(&p, exact_plan::NodesId(0), None, None);
        for button in [false, true] {
            stacking::observation(&core, &row, site, button);
        }
    }
}
