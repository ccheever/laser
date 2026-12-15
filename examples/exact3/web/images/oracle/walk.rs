#[test]
fn web_images_flow_vectors() {
    use std::io::Write;
    let mut dst = std::fs::File::create(std::env::var("FLOW_VECTORS").unwrap()).unwrap();
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    for src in INPUTS {
        let p = contract::compile(src).unwrap();
        let plan = Plan::new(&p);
        let mut seeds = vec![];
        for (site, node) in plan.view_nodes() {
            for id in node.bindings.iter() {
                let b = plan.binding(id);
                if b.kind == BindingKind::Prop && b.id == PropId::ImageSource as u16 {
                    seeds.push((
                        b.expr,
                        crate::projection::enclosing_arm(&plan, NodesId(site as u32)),
                    ));
                }
            }
        }
        let (rows, text) = ImagePlan::new(&plan).encode(&seeds);
        let mut answer = vec![];
        for s in dynamic_asset_sources(&plan, &seeds) {
            answer.extend((s.len() as u32).to_le_bytes());
            answer.extend(s.as_bytes());
        }
        writeln!(dst, "{}\t{}\t{}", hex(&rows), hex(&text), hex(&answer)).unwrap();
    }
}
