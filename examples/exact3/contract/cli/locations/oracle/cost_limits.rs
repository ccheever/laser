// Run these independently because the shipped release profile aborts on panic.
#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("LOC_WORK"), "/abi/loc.rs"));
}
include!("cost_cases.rs");

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut s = Sites::default();
    let mut p = Plan::default();
    let case = args[1].as_str();
    let names = if case == "names" {
        16000
    } else if case == "E02" {
        0
    } else {
        1
    };
    for i in (0..names).rev() {
        s.instances.push(Instance {
            component: format!("component{i:05}"),
            parent: Some(0),
        });
    }
    match case {
        "E02" | "E11" => {
            s.nodes.push(Node {
                instance: if case == "E11" { u32::MAX } else { 0 },
            });
            p.nodes.to_mut().push(NodesRow {
                node_type: 0,
                parent: None,
                arm: None,
                order: 0,
                bindings: BindingsRange { start: 0, len: 1 },
                handlers: HandlersRange { start: 0, len: 0 },
                surface: None,
            });
            p.bindings.to_mut().push(BindingsRow {
                kind: BindingKind::Prop,
                id: 0,
                expr: Code { offset: 0, len: 1 },
                written: true,
            });
        }
        "E16" => s.regions.push(0),
        "spans" => {
            for offset in (0..16000).rev() {
                p.slots.push(slot(Code { offset, len: 1 }));
            }
        }
        "names" => (),
        _ => unreachable!(),
    }
    p.code.to_mut().resize(16000, 0);
    let sites = std::sync::Arc::new(s);
    let out = match args[2].as_str() {
        "stock" => stock::SourceMap { sites }.component_code_costs(&p),
        "adapted" => mixed::SourceMap { sites }.component_code_costs(&p),
        _ => unreachable!(),
    };
    assert_eq!(out.len(), names as usize);
    black_box(out);
}
