use ce_bindings as k;
use exact_core::scene_delta::{StringProperty, TextNode};
use exact_core_plan::{paint::Reader, Site};
use exact_scene::{PaintOrder, Side, Tables};

include!("ce_facts.rs");

pub(super) fn can_change(plan: &exact_plan::Plan, site: Site) -> bool {
    let mut prior = 0;
    let (mut first, mut count) = (0, 0);
    let (mut field, mut start, mut size) = (0, 0, 0);
    loop {
        prior = k::ce_stack_query(
            site.declaration, prior, first, count, field, start, size, &plan.code,
        ).unwrap();
        match prior {
            0 => return false,
            1 => return true,
            2 => {
                let range = plan.node(exact_plan::NodesId(site.declaration)).bindings;
                (first, count) = (range.start, range.len);
            }
            3 => panic!("malformed plan binding loan"),
            token => {
                let b = plan.binding(exact_plan::BindingsId((token - 4).try_into().unwrap()));
                let style = b.kind == exact_plan::BindingKind::Style;
                field = u32::from(b.id) | ((style as u32) << 16);
                (start, size) = (b.expr.offset, b.expr.len);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Inputs(u64);

impl Inputs {
    pub fn has_effect(self) -> bool {
        k::ce_stack_effect(self.0).unwrap()
    }
    pub fn read(core: &Reader<'_>, row: &TextNode, site: Site, button: bool) -> Self {
        let (kind, mode, display, parent, z, opacity, image, semantic, material) =
            facts(core, row, site, button);
        Self(
            k::ce_stack_read(
                kind,
                mode,
                display,
                parent,
                z,
                opacity,
                image.as_bytes(),
                semantic.as_bytes(),
                material.as_bytes(),
            )
            .unwrap(),
        )
    }
}

fn update(storage: &mut Vec<u64>, key: u64, value: u64, erase: bool) {
    loop {
        match k::ce_stack_put(storage, key, value, erase).unwrap() {
            0 => return,
            u32::MAX => panic!("invalid K stacking storage"),
            capacity => storage.resize(capacity as usize, 0),
        }
    }
}

pub(super) struct Stacking(Vec<u64>);

impl Default for Stacking {
    fn default() -> Self {
        Self(vec![0])
    }
}

impl Stacking {
    pub fn visit(&mut self, node: u32, inputs: Inputs) {
        update(&mut self.0, node.into(), inputs.0, false);
    }

    pub fn publish(mut self, tables: &mut Tables, core: &Reader<'_>) {
        let mut nodes = Vec::new();
        let mut children = Vec::new();
        for row in &tables.items {
            children.extend_from_slice(&row.children);
            nodes.extend([row.node.node, u32::try_from(children.len()).unwrap()]);
        }
        let n = children.len();
        let mut dst = vec![0; 3 * n];
        let count = k::ce_stack_publish(
            &mut self.0,
            &nodes,
            &children,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut dst,
        )
        .unwrap();
        assert_ne!(count, u32::MAX);
        let rows = PaintOrder::of_mut(&mut tables.sides);
        rows.clear();
        for r in dst[..3 * count as usize].chunks_exact(3) {
            let row = PaintOrder::new(
                r[0] as u32,
                r[1] as i64,
                (r[2] & 1) as u32,
                (r[2] >> 1) as u32,
            );
            rows.insert(row.key(), (row, String::new()));
        }
        core.table_work()
            .count(|c| c.entries_compared += k::ce_stack_charge(n as u32).unwrap());
    }
}

#[cfg(debug_assertions)]
pub(super) type Written = alloc::rc::Rc<core::cell::Cell<u64>>;
#[cfg(not(debug_assertions))]
pub(super) type Written = ();

pub(super) struct Retained {
    rows: Vec<u64>,
    written: Written,
}

fn key(id: exact_core::SlotId) -> u64 {
    u64::from(id.generation) << 32 | u64::from(id.slot)
}

pub(super) struct Read(Inputs);

impl core::ops::Deref for Read {
    type Target = Inputs;
    fn deref(&self) -> &Inputs {
        &self.0
    }
}

impl Retained {
    pub fn new(written: &Written) -> Self {
        Self {
            rows: vec![0],
            written: written.clone(),
        }
    }
    pub fn insert(&mut self, id: exact_core::SlotId, input: Inputs) {
        update(&mut self.rows, key(id), input.0, false);
        #[cfg(debug_assertions)]
        self.written
            .set(k::ce_written(self.written.get(), 0, 1).unwrap());
    }
    pub fn remove(&mut self, id: &exact_core::SlotId) {
        update(&mut self.rows, key(*id), 0, true);
    }
    pub fn get(&self, id: &exact_core::SlotId) -> Option<Read> {
        match k::ce_stack_get(&self.rows, key(*id)).unwrap() {
            u64::MAX => None,
            bits => Some(Read(Inputs(bits))),
        }
    }
    pub fn len(&self) -> usize {
        k::ce_stack_count(&self.rows).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl PartialEq for Retained {
    fn eq(&self, other: &Self) -> bool {
        self.written == other.written && k::ce_stack_equal(&self.rows, &other.rows).unwrap()
    }
}

impl Clone for Retained {
    fn clone(&self) -> Self {
        let mut rows = vec![0; self.rows.len()];
        let count = k::ce_stack_clone(&self.rows, &mut rows).unwrap();
        assert_ne!(count, u32::MAX);
        #[cfg(debug_assertions)]
        self.written
            .set(k::ce_written(self.written.get(), count, 2).unwrap());
        Self {
            rows,
            written: self.written.clone(),
        }
    }
}
