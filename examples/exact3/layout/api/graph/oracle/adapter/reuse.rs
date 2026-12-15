// Public fixture surface only. Every arena and interner comes from the
// integrated layout crate. Bind the tree edits in reuse.rs to K too.
pub use actual::*;
use std::cell::OnceCell;

pub struct Expressions(Vec<u32>);
impl Expressions {
    pub fn insert(&mut self, e: CalcExpression) -> CalcId {
        assert_eq!(e.percent, Default::default());
        let id = graph_k::la_graph_calc(&mut self.0, e.px.to_bits(), e.fraction.to_bits()).unwrap();
        assert_ne!(id, u32::MAX);
        CalcId(id)
    }
}
pub struct SimpleTree {
    m: Vec<u64>,
    h: Vec<u64>,
    pub calc: Expressions,
    views: Vec<OnceCell<SubtreeDeps>>,
}
impl Default for SimpleTree {
    fn default() -> Self {
        let mut tree = Self {
            m: vec![0; 24 + 56 * 16],
            h: vec![0; 8192],
            calc: Expressions(vec![0; 113]),
            views: vec![],
        };
        tree.edit(&[0, 1], &[]);
        tree
    }
}
fn pack(k: NodeKey) -> u64 {
    ((k.generation as u64) << 32) | k.index as u64
}
fn length(v: LengthValue) -> u64 {
    match v {
        LengthValue::Auto => 0,
        LengthValue::Px(n) => (1 << 32) | n.to_bits() as u64,
        LengthValue::Percent(n) => (2 << 32) | n.to_bits() as u64,
        LengthValue::Calc(id) => (4 << 32) | id.0 as u64,
        _ => panic!("unsupported fixture style"),
    }
}
impl SimpleTree {
    fn edit(&mut self, args: &[u64], text: &[u8]) -> u64 {
        let mut reply = [0; 16];
        assert!(
            graph_k::la_graph_tree_edit(
                &mut self.m,
                &mut self.h,
                &self.calc.0,
                args,
                text,
                &mut reply
            )
            .unwrap()
        );
        self.views = vec![OnceCell::new(); 16];
        reply[0]
    }
    fn style(&mut self, op: u64, k: Option<NodeKey>, v: BoxStyle) -> u64 {
        let d = v.resolved_deps;
        assert_eq!(
            v,
            BoxStyle {
                size: v.size,
                resolved_deps: d,
                ..Default::default()
            }
        );
        self.edit(
            &[
                op,
                k.map_or(0, pack),
                k.is_some() as u64,
                length(v.size[0]),
                length(v.size[1]),
                d.percentage[0],
                d.percentage[1],
                d.calc[0],
                d.calc[1],
                d.available_block,
                d.viewport,
                d.clearance,
                d.nan_lengths,
            ],
            &[],
        )
    }
    pub fn insert(&mut self, parent: Option<NodeKey>, v: BoxStyle) -> NodeKey {
        let word = self.style(7, parent, v);
        NodeKey {
            index: word as u32,
            generation: (word >> 32) as u32,
        }
    }
    pub fn set_style(&mut self, k: NodeKey, v: BoxStyle) {
        self.style(6, Some(k), v);
    }
    pub fn begin_turn(&mut self) {
        self.edit(&[1, 0], &[]);
    }
    pub fn touch(&mut self, k: NodeKey) {
        self.edit(&[2, pack(k)], &[]);
    }
    pub fn set_text(&mut self, k: NodeKey, text: String) {
        self.edit(&[3, pack(k)], text.as_bytes());
    }
    pub fn reparent(&mut self, k: NodeKey, parent: NodeKey, i: usize) {
        self.edit(&[4, pack(k), pack(parent), i as u64], &[]);
    }
    pub fn remove(&mut self, k: NodeKey) {
        self.edit(&[5, pack(k)], &[]);
    }
    fn view(&self, k: NodeKey) -> Option<[u64; 9]> {
        let mut row = [0; 9];
        graph_k::la_graph_tree_view(&self.m, pack(k), &mut row)
            .unwrap()
            .then_some(row)
    }
    pub fn contains(&self, k: NodeKey) -> bool {
        self.view(k).is_some()
    }
    pub fn epoch(&self, k: NodeKey) -> Epoch {
        Epoch(self.view(k).unwrap()[8])
    }
    pub fn deps(&self, k: NodeKey) -> &SubtreeDeps {
        let d = self.view(k).unwrap();
        self.views[k.index as usize].get_or_init(|| SubtreeDeps {
            percentage: [d[0], d[1]],
            calc: [d[2], d[3]],
            available_block: d[4],
            viewport: d[5],
            clearance: d[6],
            nan_lengths: d[7],
        })
    }
}
