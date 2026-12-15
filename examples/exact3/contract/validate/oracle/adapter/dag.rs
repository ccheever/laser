use super::{bindings, text, word, Tape};
pub struct DagArena {
    image: Vec<u32>,
    // Stable Rust references for node(). Only K can append to the view.
    view: Vec<DagNode>,
    pub hash_cons: bool,
    pub created: usize,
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
    let xs = (0..word(s))
        .map(|_| NodeId(word(s) as usize))
        .collect::<Vec<_>>();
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
        t.cells[67] = self.created.try_into().unwrap();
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
            assert_ne!(n, u32::MAX - 1, "invalid node");
            h.truncate(h[1] as usize);
            d.truncate(n as usize);
            return (h, d);
        }
    }
    fn publish(&mut self, h: Vec<u32>, mut s: &[u8]) {
        self.image = h;
        self.created = word(&mut s) as usize;
        for _ in 0..word(&mut s) {
            self.view.push(read_node(&mut s));
        }
        assert!(s.is_empty());
    }
    fn make(&mut self, t: Tape, cmd: &[u32]) -> NodeId {
        let (h, d) = self.call(t, cmd);
        let mut s = &d[..];
        let id = NodeId(word(&mut s) as usize);
        self.publish(h, s);
        id
    }
    pub fn mk(&mut self, node: DagNode) -> NodeId {
        let mut t = self.request();
        let a = t.dag_node(&node);
        self.make(t, &[0, a, 0, 0])
    }
    pub fn node(&self, id: NodeId) -> &DagNode {
        let (_, d) = self.call(self.request(), &[4, id.0 as u32, 0, 0]);
        &self.view[word(&mut &d[..]) as usize]
    }
    pub fn mk_ternary(&mut self, c: NodeId, t: NodeId, e: NodeId) -> NodeId {
        self.make(self.request(), &[1, c.0 as u32, t.0 as u32, e.0 as u32])
    }
    pub fn mk_and(&mut self, a: NodeId, b: NodeId) -> NodeId {
        self.make(self.request(), &[2, a.0 as u32, b.0 as u32, 0])
    }
    pub fn mk_not(&mut self, a: NodeId) -> NodeId {
        self.make(self.request(), &[3, a.0 as u32, 0, 0])
    }
    pub fn merge_writes(
        &mut self,
        cond: NodeId,
        base: &BTreeMap<u32, NodeId>,
        tw: &BTreeMap<u32, NodeId>,
        ew: &BTreeMap<u32, NodeId>,
    ) -> BTreeMap<u32, NodeId> {
        let mut t = self.request();
        let cmd = [5, cond.0 as u32, t.writes(base), t.writes(tw), t.writes(ew)];
        let (h, d) = self.call(t, &cmd);
        let mut s = &d[..];
        let mut rows = BTreeMap::new();
        while word(&mut s) != 0 {
            rows.insert(word(&mut s), NodeId(word(&mut s) as usize));
        }
        self.publish(h, s);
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
        let msg = text(&mut &d[..]);
        if msg.is_empty() {
            Ok(())
        } else {
            Err(msg)
        }
    }
}
