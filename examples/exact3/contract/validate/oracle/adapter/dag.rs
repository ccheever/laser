use super::{bindings, grow, text, word, wraps, Tape};
use std::cell::RefCell;
pub struct DagArena {
    // K's workspace, lent to K on every call and kept between calls: the
    // arena ends at word 1. node() and structurally_equal() take &self in
    // Rust, and K leaves the arena unchanged for them.
    work: RefCell<(Vec<u32>, Vec<u8>)>,
    // Stable Rust references for node(). Only K can append to the view.
    view: Vec<DagNode>,
    pub hash_cons: bool,
    pub created: usize,
}

fn wide(s: &mut &[u8]) -> u64 {
    let lo = word(s) as u64;
    lo | (word(s) as u64) << 32
}
fn node_id(s: &mut &[u8]) -> NodeId {
    NodeId(usize::try_from(wide(s)).unwrap())
}
fn split(x: NodeId) -> [u32; 2] {
    Tape::id(x)
}
fn read_node(s: &mut &[u8]) -> DagNode {
    use DagNode::*;
    let k = word(s);
    let mut name = String::new();
    let x = if k == 1 {
        name = text(s);
        0
    } else {
        word(s)
    };
    let y = word(s);
    let xs = (0..word(s)).map(|_| node_id(s)).collect::<Vec<_>>();
    match k {
        0 => Number(x as u64 | ((y as u64) << 32)),
        1 => Str(name),
        2 => Bool(x != 0),
        3 => None,
        4 => Unit,
        5 => Slot(x),
        6 => Param(x as u16),
        7 => Derive(x),
        8 => Resource(x),
        9 => Some(xs[0]),
        10 => Unary(x as u8, xs[0]),
        11 => Binary(x as u8, xs[0], xs[1]),
        12 => Concat(xs[0], xs[1]),
        13 => Ternary(xs[0], xs[1], xs[2]),
        14 => StdlibCall(x as u8, xs),
        15 => List(xs),
        16 => Record(x, xs),
        17 => Field(xs[0], x as u16),
        _ => panic!(),
    }
}
impl DagArena {
    pub fn new(hash_cons: bool) -> Self {
        // vl_run builds the empty arena and its index.
        let mut t = Tape::new(3);
        t.cells[65] = hash_cons as u32;
        t.cells[66] = t.list([]);
        let bytes = t.finish();
        let mut cap = 1024;
        loop {
            let mut h = vec![0; cap];
            let mut d = vec![0; cap];
            if bindings::vl_run(&bytes, &mut h, &mut d).unwrap() != u32::MAX {
                return Self {
                    work: RefCell::new((h, d)),
                    view: vec![],
                    hash_cons,
                    created: 0,
                };
            }
            cap = grow(cap);
        }
    }
    fn request(&self) -> Tape {
        let mut t = Tape::new(3);
        t.origin = self.work.borrow().0[1] - 80;
        t.cells[65] = self.hash_cons as u32;
        let [lo, hi] = split(NodeId(self.created));
        t.cells[67] = lo;
        t.cells[68] = hi;
        t.cells[78] = (self.created == usize::MAX && wraps()) as u32;
        t
    }
    // K's answer bytes. `build` writes one command into a request whose
    // rows start where the arena ends. A refusal leaves the arena as it was
    // (a hash table K grew may stay, moving the end): grow the loans, build
    // the request again and ask again.
    fn call(&self, build: impl Fn(&mut Tape) -> Vec<u32>) -> Vec<u8> {
        loop {
            let mut t = self.request();
            let cmd = build(&mut t);
            let cmds = vec![t.row(&cmd)];
            t.cells[66] = t.list(cmds);
            let bytes = t.finish();
            let mut work = self.work.borrow_mut();
            let (h, d) = &mut *work;
            let n = bindings::vl_resume(&bytes, h, d).unwrap();
            if n == u32::MAX {
                let more = |len: usize| grow(len).max((bytes.len() + 1024).min(u32::MAX as usize));
                let (hn, dn) = (more(h.len()), more(d.len()));
                h.resize(hn, 0);
                d.resize(dn, 0);
                continue;
            }
            assert!(n != u32::MAX - 1, "invalid arena request");
            return d[..n as usize].to_vec();
        }
    }
    // K answers with status 0, or u32::MAX and the text of Rust's panic.
    // Either way K's created and its new nodes follow; Rust panics after
    // its own pushes, so they are published before the panic is raised.
    fn status(s: &mut &[u8]) -> Option<String> {
        if word(s) == u32::MAX {
            Some(text(s))
        } else {
            None
        }
    }
    fn publish(&mut self, mut s: &[u8], panic: Option<String>) {
        self.created = usize::try_from(wide(&mut s)).unwrap();
        for _ in 0..word(&mut s) {
            self.view.push(read_node(&mut s));
        }
        assert!(s.is_empty());
        if let Some(msg) = panic {
            panic!("{msg}");
        }
    }
    fn make(&mut self, build: impl Fn(&mut Tape) -> Vec<u32>) -> NodeId {
        let d = self.call(build);
        let mut s = &d[..];
        let panic = Self::status(&mut s);
        let id = if panic.is_none() { node_id(&mut s) } else { NodeId(0) };
        self.publish(s, panic);
        id
    }
    pub fn mk(&mut self, node: DagNode) -> NodeId {
        self.make(|t| vec![0, t.dag_node(&node), 0, 0])
    }
    pub fn node(&self, id: NodeId) -> &DagNode {
        let [lo, hi] = split(id);
        let d = self.call(|_| vec![4, lo, hi]);
        let mut s = &d[..];
        if let Some(msg) = Self::status(&mut s) {
            panic!("{msg}");
        }
        &self.view[node_id(&mut s).0]
    }
    pub fn mk_ternary(&mut self, c: NodeId, t: NodeId, e: NodeId) -> NodeId {
        let ([c0, c1], [t0, t1], [e0, e1]) = (split(c), split(t), split(e));
        self.make(|_| vec![1, c0, c1, t0, t1, e0, e1])
    }
    pub fn mk_and(&mut self, a: NodeId, b: NodeId) -> NodeId {
        let ([a0, a1], [b0, b1]) = (split(a), split(b));
        self.make(|_| vec![2, a0, a1, b0, b1])
    }
    pub fn mk_not(&mut self, a: NodeId) -> NodeId {
        let [a0, a1] = split(a);
        self.make(|_| vec![3, a0, a1])
    }
    pub fn merge_writes(
        &mut self,
        cond: NodeId,
        base: &BTreeMap<u32, NodeId>,
        tw: &BTreeMap<u32, NodeId>,
        ew: &BTreeMap<u32, NodeId>,
    ) -> BTreeMap<u32, NodeId> {
        let [c0, c1] = split(cond);
        let d = self.call(|t| vec![5, c0, c1, t.writes(base), t.writes(tw), t.writes(ew)]);
        let mut s = &d[..];
        let panic = Self::status(&mut s);
        let mut rows = BTreeMap::new();
        while panic.is_none() && word(&mut s) != 0 {
            rows.insert(word(&mut s), node_id(&mut s));
        }
        self.publish(s, panic);
        rows
    }
    pub fn structurally_equal(
        &self,
        a: &BodyObs,
        b: &BodyObs,
        declared: &BTreeSet<u32>,
    ) -> Result<(), String> {
        let d = self.call(|t| vec![6, t.obs(a), t.obs(b), t.list(declared.iter().copied())]);
        let mut s = &d[..];
        if let Some(msg) = Self::status(&mut s) {
            panic!("{msg}");
        }
        let msg = text(&mut s);
        if msg.is_empty() {
            Ok(())
        } else {
            Err(msg)
        }
    }
}
