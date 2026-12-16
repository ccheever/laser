use std::collections::HashMap;
type NodeKey = u32;
type ViewId = u32;
mod el {
    pub type FragmentId = usize;
    pub struct FragmentArena(pub Vec<super::Fragment>);
    impl FragmentArena {
        pub fn get(&self, id: FragmentId) -> &super::Fragment {
            &self.0[id]
        }
    }
}
struct Size {
    width: f32,
    height: f32,
}
struct Offset {
    x: f32,
    y: f32,
}
struct Edge {
    fragment: usize,
    offset: Offset,
}
struct Fragment {
    node: NodeKey,
    size: Size,
    children: Vec<Edge>,
}
struct Session {
    frames: HashMap<u32, Frame>,
}
fn from_unit(v: f32) -> f32 {
    v
}
include!("frame_methods.rs");
fn main() {
    let arena = el::FragmentArena(vec![
        Fragment {
            node: 0,
            size: Size {
                width: 3.0,
                height: 4.0,
            },
            children: vec![Edge {
                fragment: 1,
                offset: Offset { x: -0.75, y: 0.25 },
            }],
        },
        Fragment {
            node: 1,
            size: Size {
                width: 1.125,
                height: 2.875,
            },
            children: vec![],
        },
    ]);
    let mut session = Session {
        frames: HashMap::new(),
    };
    walk_fragments(
        &arena,
        0,
        0.5,
        0.125,
        &HashMap::from([(0, 41), (1, 41)]),
        &mut session.frames,
    );
    for id in [41, 42] {
        let f = session.frame(id);
        for (i, v) in [f.x, f.y, f.width, f.height].iter().enumerate() {
            println!("const CLI_FRAME_{id}_{i}: u32={}", v.to_bits());
        }
    }
}
