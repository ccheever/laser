#[derive(Clone, Copy, PartialEq)]
enum Stages { Vertex, Fragment }
#[derive(Clone, Copy, PartialEq)]
enum Compare { Never, Always }
struct Depth { write: bool, compare: Compare }
struct Pipeline {
    vertex_entry: u32,
    fragment_entry: Option<u32>,
    targets: Vec<()>,
    depth: Option<Depth>,
    vertices: Vec<()>,
}
struct Slots { vertex_buffer_slots: Vec<()> }

fn plan(d: &Pipeline, slots: &Slots) {
    let mut trace=0u64;
    // STAGES
        let valid=!(/* SLOTS */);
        println!("gm_resources_slots(vertex: {}, supplied: {}, expected: {})=={valid}",
                 stage==Stages::Vertex,slots.vertex_buffer_slots.len(),d.vertices.len());
        trace=trace*8+if stage==Stages::Vertex {1} else {2};
    }
    trace=trace*8+3;
    // COLORS
        trace=trace*8+4;
    }
    // DEPTH
        trace=trace*8+5;
    }
    // STATE
        trace=trace*8+6;
        true
    } else {false};
    println!("gm_test_plan(fragment: {}, targets: {}, depth: {}, enabled: {depth}, expected: {trace})",
             d.fragment_entry.is_some(), d.targets.len(), d.depth.is_some());
}
fn main() {
    for entry in [None,Some(1)] {
        for n in [0,1,2,8] {
            for depth in [None,Some(Depth{write:false,compare:Compare::Always}),Some(Depth{write:true,compare:Compare::Never})] {
                plan(&Pipeline {vertex_entry:0, fragment_entry:entry,targets:vec![();n],depth,vertices:vec![();1]},
                     &Slots{vertex_buffer_slots:vec![();n]});
            }
        }
    }
    // CHARGES
}
