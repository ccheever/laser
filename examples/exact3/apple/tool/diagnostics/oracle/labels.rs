// This example links the pin before any production modules are replaced.
use exact_apple_tool::selection;
use exact_plan::BindingKind;
use serde_json::json;
#[allow(dead_code)]
mod views {
    include!("label_views.in");
}
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    include!("label_inputs.in");
}

fn record(p: &exact_plan::Plan, refused: Vec<(u32, &'static str)>) {
    let v = views::project(p);
    let mut jobs = vec![];
    let mut answers = vec![];
    let mut names = std::collections::BTreeMap::new();
    assert_eq!(p.handlers.len(), 0);
    for (site, node) in p.nodes.iter().enumerate() {
        for id in node.bindings.iter() {
            let b = p.binding(id);
            if b.kind == BindingKind::Style {
                jobs.extend([site as u32, id.0, 0]);
                let (name, ok) = exact_apple_stamp::classify::uikit_node_style(
                    p,
                    exact_plan::NodesId(site as u32),
                    &b,
                    false,
                    false,
                );
                names.insert(name, b.id as u32);
                answers.push(u8::from(ok));
            }
        }
    }
    assert_eq!(answers.len(), 1);
    use exact_core_plan::presentation;
    let t = views::bytecode::Tables::new(p);
    let (catalogue, metrics) = views::stamp_inputs(p, &jobs);
    let providers: Vec<_> = jobs
        .chunks_exact(3)
        .zip(&catalogue)
        .map(|(job, &bits)| {
            let b = p.bindings.get(job[1] as usize).unwrap();
            bits | u8::from(presentation::carries(p, &b)) << 3
                | u8::from(presentation::planar_rotation(p, &b).is_some()) << 4
        })
        .collect();
    let blank = hex(&vec![0; p.nodes.len()]);
    let rows: Vec<_> = refused
        .iter()
        .flat_map(|(i, name)| [*i, names[name]])
        .collect();
    println!(
        "{}",
        json!({"rulings":rows,"refused":refused,"jobs":jobs,"answers":hex(&answers),
        "bc": t.p, "names": hex(&t.text), "catalogue":hex(&catalogue),
        "sites":views::sites(p),"providers":hex(&providers),"metrics":hex(&metrics),
        "handles":[],"tier":false,"canvas":false,"scope":blank,"pan":blank,
        "nodes":hex(&v.nodes),"bindings":hex(&v.bindings),"pool":hex(&p.code),
        "spans":hex(&v.spans),"text":hex(&v.text)})
    );
}
