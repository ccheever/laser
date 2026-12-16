// Compile the pinned runs() body unchanged over generated plan facts.
// Inputs that need expression evaluation are supplied to both arms.
include!(env!("BINDINGS"));
#[derive(Clone, Copy, PartialEq)]
struct NodesId(u32);
#[derive(Clone, Copy, PartialEq)]
struct ArmsId(u32);
#[derive(Clone, Copy, PartialEq)]
enum RegionKind {
    When,
    Match,
    Each,
}
#[derive(Clone, Copy)]
struct Span(u32);
impl Span {
    fn iter(self) -> impl Iterator<Item = ArmsId> {
        (self.0..self.0 + 2).map(ArmsId)
    }
}
#[derive(Clone, PartialEq)]
enum Value {
    Bool(bool),
    Option(Option<()>),
    List(Vec<()>),
}
#[derive(Clone, Copy)]
struct Node {
    order: u32,
    flags: u32,
    arm: Option<ArmsId>,
}
struct Region {
    kind: RegionKind,
    order: u32,
    arms: Span,
    subject: usize,
}
struct Plan {
    nodes: Vec<Node>,
    regions: Vec<Region>,
    values: Vec<Option<Value>>,
}
impl Plan {
    fn nodes_at(
        &self,
        c: Option<NodesId>,
        a: Option<ArmsId>,
    ) -> impl Iterator<Item = (usize, Node)> + '_ {
        self.nodes
            .iter()
            .copied()
            .enumerate()
            .filter(move |(i, n)| *i > 0 && n.arm == a && (a.is_some() || c == Some(NodesId(0))))
    }
    fn regions_at(
        &self,
        c: Option<NodesId>,
        a: Option<ArmsId>,
    ) -> impl Iterator<Item = (usize, &Region)> {
        self.regions
            .iter()
            .enumerate()
            .filter(move |_| a.is_none() && c == Some(NodesId(0)))
    }
    fn node(&self, id: NodesId) -> Node {
        self.nodes[id.0 as usize]
    }
}
fn visibility(_: &Plan, n: &Node) -> (bool, bool) {
    (n.flags & 1 != 0, n.flags & 2 != 0)
}
fn top(_: &Plan, n: &Node) -> bool {
    n.flags & 4 != 0
}
fn marked(_: &Plan, n: &Node) -> bool {
    n.flags & 8 != 0
}
fn bottom(_: &Plan, n: &Node) -> bool {
    n.flags & 16 != 0
}
enum PropId {
    AccessibilityElementsHidden,
}
mod projection {
    pub mod props {
        use super::super::*;
        pub struct Binding {
            pub expr: usize,
        }
        pub fn binding(p: &Plan, site: usize, _: PropId) -> Option<Binding> {
            (p.nodes[site].flags & 32 != 0).then_some(Binding {
                expr: p.values.len(),
            })
        }
    }
}
mod expr {
    use super::*;
    pub fn constant(p: &Plan, id: usize, _: &()) -> Option<Value> {
        p.values.get(id).cloned().unwrap_or(Some(Value::Bool(true)))
    }
}
include!(env!("GROUPED_RUNS"));

fn main() {
    let x = u32::MAX;
    let mut seed = 0x706c616eu32;
    let mut roll = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let mut refusals = 0;
    let mut cases = 0;
    for i in 0..4096 {
        let mut p = Plan {
            nodes: vec![Node {
                arm: None,
                flags: 0,
                order: 0,
            }],
            regions: vec![],
            values: vec![],
        };
        let mut nodes = vec![0, x, x, 0, 0, 0, 0, 0];
        let mut regions = vec![];
        let mut arms = vec![];
        let mut facts = vec![];
        for r in 0..3u32 {
            let kind = [RegionKind::When, RegionKind::Match, RegionKind::Each][r as usize];
            let order = roll() % 10;
            regions.extend([r, 0, x, order, 0, 0, 0, 0, r * 2, 2]);
            arms.extend([r, r]);
            p.regions.push(Region {
                kind,
                order,
                arms: Span(r * 2),
                subject: r as usize,
            });
            let n = roll() % 4;
            let known = roll() % 3 != 0;
            facts.extend([if known { r + 1 } else { 0 }, n]);
            p.values.push(known.then(|| match kind {
                RegionKind::When => Value::Bool(n != 0),
                RegionKind::Match => Value::Option((n != 0).then_some(())),
                RegionKind::Each => Value::List(vec![(); n as usize]),
            }));
        }
        for j in 0..30 {
            let a = roll() % 9;
            let arm = if a < 6 { Some(ArmsId(a)) } else { None };
            let order = roll() % 10;
            let flags = if i % 4 == 0 && j % 4 == 0 {
                9
            } else if i % 4 == 0 {
                7
            } else {
                roll() % 64
            };
            nodes.extend([
                0,
                if a < 6 { x } else { 0 },
                if a < 6 { a } else { x },
                order,
                0,
                0,
                0,
                0,
            ]);
            p.nodes.push(Node { order, flags, arm });
        }
        let mut dst = [0; 144];
        let count = ffi::web_grouped_program(
            &nodes,
            &regions,
            &arms,
            &[x; 3],
            &[0; 3],
            &facts,
            &[0, 1, 2],
            0,
            &mut dst,
        )
        .unwrap();
        let words = &mut dst[..usize::try_from(count).unwrap()];
        for row in words.chunks_exact_mut(3).filter(|v| v[0] == 0) {
            row[2] = p.nodes[row[1] as usize].flags;
        }
        let expected = runs(&p, Some(NodesId(0)), None, 0)
            .err()
            .map_or(-1, |i| i as i64);
        assert_eq!(ffi::web_grouped_runs(words).unwrap(), expected, "case {i}");
        refusals += usize::from(expected != -1);
        cases += 1;
    }
    assert!(refusals > 0 && refusals < cases);
    println!("{cases} {refusals}");
}
