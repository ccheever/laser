use crate::distribution::Target;
use crate::geometry::*;
#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;
use exact_layout::*;
use flex_k as k;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastPathExitReason {
    pub node: NodeKey,
    pub property: &'static str,
}

fn node(n: u64) -> NodeKey {
    NodeKey {
        index: n as u32,
        generation: (n >> 32) as u32,
    }
}
fn reason(n: u64, id: u64) -> Option<FastPathExitReason> {
    if id == 0 {
        return None;
    }
    let mut text = [0; 32];
    let len = k::fx_property_text(id as u32, &mut text).unwrap();
    let property = NAMES[id as usize];
    assert_eq!(property.as_bytes(), &text[..len as usize]);
    Some(FastPathExitReason {
        node: node(n),
        property,
    })
}
pub(crate) fn in_flow(s: &BoxStyle) -> bool {
    k::fx_in_flow(s.position as u32).unwrap()
}

#[derive(Clone, Copy)]
pub(crate) struct Admission {
    pub exit: Option<FastPathExitReason>,
    state: [u64; 6],
}
impl Admission {
    pub fn new(
        node: NodeKey,
        s: &BoxStyle,
        c: &Container,
        space: &ConstraintSpace,
        calc: &CalcTable,
    ) -> Self {
        let mut state = [0; 6];
        k::fx_admit_parent(&parent_words(node, s, c, space, calc), &mut state).unwrap();
        Self {
            exit: reason(state[4], state[5]),
            state,
        }
    }
    pub fn item(
        &mut self,
        node: NodeKey,
        parent: &BoxStyle,
        s: &BoxStyle,
        c: &Container,
        calc: &CalcTable,
    ) -> Result<(), UnitDiagnostic> {
        let status =
            k::fx_admit_item(&child_words(node, parent, s, c, calc), &mut self.state).unwrap();
        self.exit = reason(self.state[4], self.state[5]);
        check(status)
    }
    pub fn finish(mut self, node: NodeKey) -> Option<FastPathExitReason> {
        k::fx_admit_finish(key(node), &mut self.state).unwrap();
        reason(self.state[4], self.state[5])
    }
}
#[derive(Default)]
pub(crate) struct Bases {
    pub growing_total: i64,
    pub grows: f64,
    pub shrink: Option<NodeKey>,
}
impl Bases {
    fn words(&self) -> [u64; 4] {
        [
            self.growing_total as u64,
            self.grows.to_bits(),
            self.shrink.map_or(0, key),
            self.shrink.is_some() as u64,
        ]
    }
    pub fn add(&mut self, n: NodeKey, base: U, s: &BoxStyle) {
        let mut v = self.words();
        k::fx_bases_add(
            &mut v,
            key(n),
            base.raw(),
            s.flex_grow.to_bits(),
            s.flex_shrink.to_bits(),
        )
        .unwrap();
        self.growing_total = v[0] as i64;
        self.grows = f64::from_bits(v[1]);
        self.shrink = (v[3] != 0).then(|| node(v[2]));
    }
    pub fn exit(&self, capacity: i64, hypothetical: i64) -> Option<FastPathExitReason> {
        let v = k::fx_bases_exit(&self.words(), capacity, hypothetical).unwrap();
        reason(v.node, v.property as u64)
    }
}
pub(crate) struct Stack(k::FxStack);
impl Stack {
    pub fn new(capacity: i64, bases: &Bases, items: &[Target]) -> Self {
        Self(
            k::fx_stack_start(
                capacity,
                bases.growing_total,
                items.len().try_into().unwrap(),
            )
            .unwrap(),
        )
    }
    pub fn step(&mut self, items: &mut [Target]) -> bool {
        let index = k::fx_stack_index(self.0).unwrap();
        let t = &mut items[index as usize];
        t.size = U::from_raw(
            k::fx_stack_step(
                &mut self.0,
                t.css.base.raw(),
                t.css.grow.to_bits(),
                t.through.to_bits(),
            )
            .unwrap(),
        );
        self.0.index == 0
    }
}

pub fn diagnose_fast_path_exit(
    tree: &dyn LayoutTree,
    root: NodeKey,
    space: &ConstraintSpace,
) -> Result<Option<FastPathExitReason>, UnitDiagnostic> {
    let s = tree.style(root);
    let calc = tree.calc_table();
    let c = Container::new(s, space, calc)?;
    let d = parent_words(root, s, &c, space, calc);
    let mut state = [0; 13];
    k::fx_diagnose_start(&d, &mut state).unwrap();
    let mut walk = vec![0; 5];
    assert!(k::la_box_children_new(&mut walk, root.index, root.generation).unwrap());
    loop {
        let mut query = [0; 3];
        let request = k::la_box_children_request(&walk, &mut query).unwrap();
        let owner = NodeKey {
            index: query[0],
            generation: query[1],
        };
        let (scan, edge) = match request {
            0 => break,
            5 => {
                let text = tree.text_source(owner).0.as_bytes();
                (
                    k::la_rendered_text(text, tree.text_style(owner).white_space as u32).unwrap()
                        as u32,
                    None,
                )
            }
            6 => (0, tree.children(owner).get(query[2] as usize).copied()),
            _ => unreachable!(),
        };
        let n = edge.unwrap_or_default();
        let display = edge.map_or(0, |x| tree.style(x).display as u32);
        let mut child = [0; 2];
        match k::la_box_children_step(
            &mut walk,
            scan,
            edge.is_some(),
            n.index,
            n.generation,
            display,
            &mut child,
        )
        .unwrap()
        {
            0 => break,
            1 => (),
            2 | 3 => {
                let n = NodeKey {
                    index: child[0],
                    generation: child[1],
                };
                check(
                    k::fx_diagnose_child(&child_words(n, s, tree.style(n), &c, calc), &mut state)
                        .unwrap(),
                )?;
            }
            4 => walk.resize(walk.len() * 2, 0),
            _ => unreachable!(),
        }
    }
    let v = k::fx_diagnose_fast_path_exit(&state_words(&c), d[95] != 0, d[96] as i32, &mut state)
        .unwrap();
    Ok(reason(v.node, v.property as u64))
}
