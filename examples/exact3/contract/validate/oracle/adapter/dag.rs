use super::{bindings, text, word, Tape};
pub struct DagArena {
    image: Vec<u32>,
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
        let mut a = Self {
            image: vec![],
            view: vec![],
            hash_cons,
            created: 0,
        };
        let t = a.request();
        let (h, _) = a.call(t, &[]);
        a.image = h;
        a
    }
    fn request(&self) -> Tape {
        let mut t = Tape::new(3);
        if !self.image.is_empty() {
            t.cells.clone_from(&self.image);
        }
        t.cells[65] = self.hash_cons as u32;
        let [lo, hi] = split(NodeId(self.created));
        t.cells[67] = lo;
        t.cells[68] = hi;
        t
    }
    fn call(&self, mut t: Tape, cmd: &[u32]) -> (Vec<u32>, Vec<u8>) {
        let cmds = if cmd.is_empty() {
            vec![]
        } else {
            vec![t.row(cmd)]
        };
        t.cells[66] = t.list(cmds);
        let bytes = t.finish();
        let mut cap = 1024.max(bytes.len());
        loop {
            let mut h = vec![0; cap];
            let mut d = vec![0; cap];
            let n = bindings::vl_run(&bytes, &mut h, &mut d).unwrap();
            if n == u32::MAX {
                cap *= 2;
                continue;
            }
            h.truncate(h[1] as usize);
            d.truncate(n as usize);
            return (h, d);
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
    fn publish(&mut self, h: Vec<u32>, mut s: &[u8], panic: Option<String>) {
        self.image = h;
        self.created = usize::try_from(wide(&mut s)).unwrap();
        for _ in 0..word(&mut s) {
            self.view.push(read_node(&mut s));
        }
        assert!(s.is_empty());
        if let Some(msg) = panic {
            panic!("{msg}");
        }
    }
    fn make(&mut self, t: Tape, cmd: &[u32]) -> NodeId {
        let (h, d) = self.call(t, cmd);
        let mut s = &d[..];
        let panic = Self::status(&mut s);
        let id = if panic.is_none() { node_id(&mut s) } else { NodeId(0) };
        self.publish(h, s, panic);
        id
    }
    pub fn mk(&mut self, node: DagNode) -> NodeId {
        let mut t = self.request();
        let a = t.dag_node(&node);
        self.make(t, &[0, a, 0, 0])
    }
    pub fn node(&self, id: NodeId) -> &DagNode {
        let [lo, hi] = split(id);
        let (_, d) = self.call(self.request(), &[4, lo, hi]);
        let mut s = &d[..];
        if let Some(msg) = Self::status(&mut s) {
            panic!("{msg}");
        }
        &self.view[node_id(&mut s).0]
    }
    pub fn mk_ternary(&mut self, c: NodeId, t: NodeId, e: NodeId) -> NodeId {
        let ([c0, c1], [t0, t1], [e0, e1]) = (split(c), split(t), split(e));
        self.make(self.request(), &[1, c0, c1, t0, t1, e0, e1])
    }
    pub fn mk_and(&mut self, a: NodeId, b: NodeId) -> NodeId {
        let ([a0, a1], [b0, b1]) = (split(a), split(b));
        self.make(self.request(), &[2, a0, a1, b0, b1])
    }
    pub fn mk_not(&mut self, a: NodeId) -> NodeId {
        let [a0, a1] = split(a);
        self.make(self.request(), &[3, a0, a1])
    }
    pub fn merge_writes(
        &mut self,
        cond: NodeId,
        base: &BTreeMap<u32, NodeId>,
        tw: &BTreeMap<u32, NodeId>,
        ew: &BTreeMap<u32, NodeId>,
    ) -> BTreeMap<u32, NodeId> {
        let mut t = self.request();
        let [c0, c1] = split(cond);
        let cmd = [5, c0, c1, t.writes(base), t.writes(tw), t.writes(ew)];
        let (h, d) = self.call(t, &cmd);
        let mut s = &d[..];
        let panic = Self::status(&mut s);
        let mut rows = BTreeMap::new();
        while panic.is_none() && word(&mut s) != 0 {
            rows.insert(word(&mut s), node_id(&mut s));
        }
        self.publish(h, s, panic);
        rows
    }
    pub fn structurally_equal(
        &self,
        a: &BodyObs,
        b: &BodyObs,
        declared: &BTreeSet<u32>,
    ) -> Result<(), String> {
        let mut t = self.request();
        let cmd = [6, t.obs(a), t.obs(b), t.list(declared.iter().copied())];
        let (_, d) = self.call(t, &cmd);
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
