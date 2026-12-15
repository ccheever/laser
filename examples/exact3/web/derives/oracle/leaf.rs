// The extracted writers read only these plan facts. This fixture does
// not stand in for slot selection or any other plan analysis.
use std::cell::Cell;

struct Facts {
    covered_regions: Cell<bool>,
    flat_view: Cell<bool>,
    development: bool,
}

struct Plan {
    facts: Facts,
    flags: u32,
    resource_pages: Vec<()>,
    reached: Vec<u32>,
    selected: Vec<u32>,
}

mod mode {
    pub fn changing(p: &super::Plan) -> bool { p.flags & 2 != 0 }
}

mod list_window {
    pub fn enabled(p: &super::Plan) -> bool { p.flags & 8 != 0 }
}

mod resource {
    pub fn slots(p: &super::Plan) -> &[u32] { &p.reached }
}

fn leaf_cases() {
    let mut plan = Plan {
        facts: Facts {
            covered_regions: Cell::new(false),
            flat_view: Cell::new(false),
            development: false,
        },
        flags: 0,
        resource_pages: vec![()],
        reached: (0..13).collect(),
        selected: vec![0, 2, 12],
    };
    leaf::cases(&mut plan);
}
