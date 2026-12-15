use exact_core_plan::Site;
use std::cell::RefCell;

struct Probe<'a> {
    plan: &'a exact_plan::Plan,
    reads: RefCell<Vec<u32>>,
}

impl std::ops::Deref for Probe<'_> {
    type Target = exact_plan::Plan;
    fn deref(&self) -> &Self::Target { self.plan }
}

impl Probe<'_> {
    fn binding(&self, id: exact_plan::BindingsId) -> exact_plan::BindingsRow {
        self.reads.borrow_mut().push(id.0);
        self.plan.binding(id)
    }
}

mod k { include!(env!("CE_PAINT_RS")); }

mod stock {
    use super::*;
    // STOCK
}
mod adapter {
    use super::*;
    // ADAPTER
}

fn main() {
    let label = include_str!("../tests/fixtures/opacity-label.contract");
    let extra = "      view opacity=(dim ? 0.75 : 1) width=32 height=1\n";
    let mut total = 0;
    let mut skipped = 0;
    let mut reads = 0;
    for source in [
        include_str!("../tests/fixtures/opacity-only.contract").to_owned(),
        label.to_owned(),
        label.to_owned() + &extra.repeat(8),
        label.to_owned() + &extra.repeat(64),
    ] {
        let p = contract::compile(&source).unwrap();
        let probe = Probe { plan: &p, reads: RefCell::new(Vec::new()) };
        for (i, node) in p.nodes.iter().enumerate() {
            let mut site = Site::with_styles(&p, exact_plan::NodesId(i as u32), None, None);
            let changed = stock::can_change(&probe, site);
            let expected = probe.reads.take();
            assert_eq!(adapter::can_change(&probe, site), changed);
            assert_eq!(probe.reads.take(), expected);
            reads += expected.len();
            skipped += node.bindings.len as usize - expected.len();
            total += 1;
            site.declaration = exact_core_plan::lists::VIEW;
            assert!(!stock::can_change(&probe, site));
            assert!(!adapter::can_change(&probe, site));
            assert!(probe.reads.take().is_empty());
        }
    }
    assert!(skipped > 0);
    println!("{total} {reads} {skipped}");
}
