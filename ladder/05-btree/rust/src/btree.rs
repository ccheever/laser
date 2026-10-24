//! A B-tree of minimum degree 4 (CLRS chapter 18) mapping u64 keys to byte
//! strings. Nodes live in an arena and are addressed by u32 indices; values
//! live in a separate slab so nodes stay small and `Copy`.

pub const T: usize = 4;
const MAXK: usize = 2 * T - 1;
const MINK: usize = T - 1;

#[derive(Clone, Copy)]
struct Node {
    keys: [u64; MAXK],
    vals: [u32; MAXK],
    kids: [u32; MAXK + 1],
    n: u8,
    leaf: bool,
}

impl Node {
    fn empty(leaf: bool) -> Node {
        Node { keys: [0; MAXK], vals: [0; MAXK], kids: [0; MAXK + 1], n: 0, leaf }
    }

    /// Index of the first key >= k (equals n if none).
    #[inline]
    fn lower_bound(&self, k: u64) -> usize {
        let n = self.n as usize;
        let mut i = 0;
        while i < n && self.keys[i] < k {
            i += 1;
        }
        i
    }
}

pub struct Tree {
    nodes: Vec<Node>,
    free_nodes: Vec<u32>,
    root: u32,
    node_count: usize,
    len: usize,
    values: Vec<Box<[u8]>>,
    free_vals: Vec<u32>,
}

impl Tree {
    pub fn new() -> Tree {
        Tree {
            nodes: vec![Node::empty(true)],
            free_nodes: Vec::new(),
            root: 0,
            node_count: 1,
            len: 0,
            values: Vec::new(),
            free_vals: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn node_count(&self) -> usize {
        self.node_count
    }

    pub fn height(&self) -> usize {
        let mut h = 1;
        let mut x = self.root as usize;
        while !self.nodes[x].leaf {
            x = self.nodes[x].kids[0] as usize;
            h += 1;
        }
        h
    }

    fn alloc_node(&mut self, leaf: bool) -> usize {
        self.node_count += 1;
        match self.free_nodes.pop() {
            Some(i) => {
                self.nodes[i as usize] = Node::empty(leaf);
                i as usize
            }
            None => {
                self.nodes.push(Node::empty(leaf));
                self.nodes.len() - 1
            }
        }
    }

    fn free_node(&mut self, i: usize) {
        self.node_count -= 1;
        self.free_nodes.push(i as u32);
    }

    fn alloc_val(&mut self, v: Box<[u8]>) -> u32 {
        match self.free_vals.pop() {
            Some(i) => {
                self.values[i as usize] = v;
                i
            }
            None => {
                self.values.push(v);
                (self.values.len() - 1) as u32
            }
        }
    }

    fn free_val(&mut self, i: u32) {
        self.values[i as usize] = Box::default();
        self.free_vals.push(i);
    }

    /// Locates key k as (node, index).
    fn find(&self, k: u64) -> Option<(usize, usize)> {
        let mut x = self.root as usize;
        loop {
            let node = &self.nodes[x];
            let i = node.lower_bound(k);
            if i < node.n as usize && node.keys[i] == k {
                return Some((x, i));
            }
            if node.leaf {
                return None;
            }
            x = node.kids[i] as usize;
        }
    }

    pub fn get(&self, k: u64) -> Option<&[u8]> {
        self.find(k).map(|(x, i)| &*self.values[self.nodes[x].vals[i] as usize])
    }

    /// Inserts or replaces; returns true when the key was newly inserted.
    pub fn put(&mut self, k: u64, v: &[u8]) -> bool {
        if let Some((x, i)) = self.find(k) {
            let slot = self.nodes[x].vals[i] as usize;
            self.values[slot] = v.into();
            false
        } else {
            self.insert_new(k, v.into());
            true
        }
    }

    /// B-TREE-INSERT of a key known to be absent.
    pub fn insert_new(&mut self, k: u64, v: Box<[u8]>) {
        let vi = self.alloc_val(v);
        self.len += 1;
        let r = self.root as usize;
        let mut x = r;
        if self.nodes[r].n as usize == MAXK {
            let s = self.alloc_node(false);
            self.nodes[s].kids[0] = r as u32;
            self.root = s as u32;
            self.split_child(s, 0);
            x = s;
        }
        loop {
            let node = &self.nodes[x];
            let mut i = node.lower_bound(k);
            if node.leaf {
                let node = &mut self.nodes[x];
                let n = node.n as usize;
                node.keys.copy_within(i..n, i + 1);
                node.vals.copy_within(i..n, i + 1);
                node.keys[i] = k;
                node.vals[i] = vi;
                node.n += 1;
                return;
            }
            let c = node.kids[i] as usize;
            if self.nodes[c].n as usize == MAXK {
                self.split_child(x, i);
                if k > self.nodes[x].keys[i] {
                    i += 1;
                }
            }
            x = self.nodes[x].kids[i] as usize;
        }
    }

    /// B-TREE-SPLIT-CHILD: child i of x is full; its median moves up into x.
    fn split_child(&mut self, x: usize, i: usize) {
        let yi = self.nodes[x].kids[i] as usize;
        let mut y = self.nodes[yi];
        let zi = self.alloc_node(y.leaf);
        let z = &mut self.nodes[zi];
        z.n = MINK as u8;
        z.keys[..MINK].copy_from_slice(&y.keys[T..]);
        z.vals[..MINK].copy_from_slice(&y.vals[T..]);
        if !y.leaf {
            z.kids[..T].copy_from_slice(&y.kids[T..]);
        }
        y.n = MINK as u8;
        let (mk, mv) = (y.keys[MINK], y.vals[MINK]);
        self.nodes[yi] = y;
        let x = &mut self.nodes[x];
        let n = x.n as usize;
        x.keys.copy_within(i..n, i + 1);
        x.vals.copy_within(i..n, i + 1);
        x.kids.copy_within(i + 1..n + 1, i + 2);
        x.keys[i] = mk;
        x.vals[i] = mv;
        x.kids[i + 1] = zi as u32;
        x.n += 1;
    }

    /// Removes k if present; returns whether it was.
    pub fn remove(&mut self, k: u64) -> bool {
        if self.find(k).is_none() {
            return false;
        }
        let r = self.root as usize;
        let vi = self.delete(r, k);
        self.free_val(vi);
        self.len -= 1;
        let r = self.root as usize;
        if self.nodes[r].n == 0 && !self.nodes[r].leaf {
            self.root = self.nodes[r].kids[0];
            self.free_node(r);
        }
        true
    }

    /// B-TREE-DELETE of a key present in x's subtree; returns its value slot.
    fn delete(&mut self, x: usize, k: u64) -> u32 {
        let node = self.nodes[x];
        let n = node.n as usize;
        let i = node.lower_bound(k);
        if i < n && node.keys[i] == k {
            if node.leaf {
                // Case 1.
                let node = &mut self.nodes[x];
                let v = node.vals[i];
                node.keys.copy_within(i + 1..n, i);
                node.vals.copy_within(i + 1..n, i);
                node.n -= 1;
                return v;
            }
            let (y, z) = (node.kids[i] as usize, node.kids[i + 1] as usize);
            if self.nodes[y].n as usize >= T {
                // Case 2a: predecessor.
                let pk = self.max_key(y);
                let pv = self.delete(y, pk);
                let node = &mut self.nodes[x];
                let old = node.vals[i];
                node.keys[i] = pk;
                node.vals[i] = pv;
                return old;
            }
            if self.nodes[z].n as usize >= T {
                // Case 2b: successor.
                let sk = self.min_key(z);
                let sv = self.delete(z, sk);
                let node = &mut self.nodes[x];
                let old = node.vals[i];
                node.keys[i] = sk;
                node.vals[i] = sv;
                return old;
            }
            // Case 2c.
            self.merge(x, i);
            return self.delete(y, k);
        }
        // Case 3.
        let mut c = node.kids[i] as usize;
        if self.nodes[c].n as usize == MINK {
            if i > 0 && self.nodes[node.kids[i - 1] as usize].n as usize >= T {
                self.rotate_right(x, i);
            } else if i < n && self.nodes[node.kids[i + 1] as usize].n as usize >= T {
                self.rotate_left(x, i);
            } else if i > 0 {
                self.merge(x, i - 1);
                c = node.kids[i - 1] as usize;
            } else {
                self.merge(x, i);
            }
        }
        self.delete(c, k)
    }

    fn max_key(&self, mut x: usize) -> u64 {
        loop {
            let node = &self.nodes[x];
            if node.leaf {
                return node.keys[node.n as usize - 1];
            }
            x = node.kids[node.n as usize] as usize;
        }
    }

    fn min_key(&self, mut x: usize) -> u64 {
        loop {
            let node = &self.nodes[x];
            if node.leaf {
                return node.keys[0];
            }
            x = node.kids[0] as usize;
        }
    }

    /// Merges child i+1 of x and the separating key i into child i.
    fn merge(&mut self, x: usize, i: usize) {
        let mut xn = self.nodes[x];
        let (yi, zi) = (xn.kids[i] as usize, xn.kids[i + 1] as usize);
        let mut y = self.nodes[yi];
        let z = self.nodes[zi];
        let (yn, zn) = (y.n as usize, z.n as usize);
        y.keys[yn] = xn.keys[i];
        y.vals[yn] = xn.vals[i];
        y.keys[yn + 1..yn + 1 + zn].copy_from_slice(&z.keys[..zn]);
        y.vals[yn + 1..yn + 1 + zn].copy_from_slice(&z.vals[..zn]);
        if !y.leaf {
            y.kids[yn + 1..yn + 2 + zn].copy_from_slice(&z.kids[..zn + 1]);
        }
        y.n = (yn + 1 + zn) as u8;
        let n = xn.n as usize;
        xn.keys.copy_within(i + 1..n, i);
        xn.vals.copy_within(i + 1..n, i);
        xn.kids.copy_within(i + 2..n + 1, i + 1);
        xn.n -= 1;
        self.nodes[yi] = y;
        self.nodes[x] = xn;
        self.free_node(zi);
    }

    /// Moves a key from child i-1 through x into the front of child i.
    fn rotate_right(&mut self, x: usize, i: usize) {
        let mut xn = self.nodes[x];
        let (li, ci) = (xn.kids[i - 1] as usize, xn.kids[i] as usize);
        let mut l = self.nodes[li];
        let mut c = self.nodes[ci];
        let (ln, cn) = (l.n as usize, c.n as usize);
        c.keys.copy_within(0..cn, 1);
        c.vals.copy_within(0..cn, 1);
        c.keys[0] = xn.keys[i - 1];
        c.vals[0] = xn.vals[i - 1];
        if !c.leaf {
            c.kids.copy_within(0..cn + 1, 1);
            c.kids[0] = l.kids[ln];
        }
        xn.keys[i - 1] = l.keys[ln - 1];
        xn.vals[i - 1] = l.vals[ln - 1];
        l.n -= 1;
        c.n += 1;
        self.nodes[x] = xn;
        self.nodes[li] = l;
        self.nodes[ci] = c;
    }

    /// Moves a key from child i+1 through x onto the end of child i.
    fn rotate_left(&mut self, x: usize, i: usize) {
        let mut xn = self.nodes[x];
        let (ci, ri) = (xn.kids[i] as usize, xn.kids[i + 1] as usize);
        let mut c = self.nodes[ci];
        let mut r = self.nodes[ri];
        let (cn, rn) = (c.n as usize, r.n as usize);
        c.keys[cn] = xn.keys[i];
        c.vals[cn] = xn.vals[i];
        xn.keys[i] = r.keys[0];
        xn.vals[i] = r.vals[0];
        if !c.leaf {
            c.kids[cn + 1] = r.kids[0];
            r.kids.copy_within(1..rn + 1, 0);
        }
        r.keys.copy_within(1..rn, 0);
        r.vals.copy_within(1..rn, 0);
        r.n -= 1;
        c.n += 1;
        self.nodes[x] = xn;
        self.nodes[ci] = c;
        self.nodes[ri] = r;
    }

    /// The first record with key >= k.
    pub fn seek(&self, k: u64) -> Option<(u64, &[u8])> {
        let mut best = None;
        let mut x = self.root as usize;
        loop {
            let node = &self.nodes[x];
            let i = node.lower_bound(k);
            if i < node.n as usize {
                best = Some((node.keys[i], node.vals[i]));
                if node.keys[i] == k {
                    break;
                }
            }
            if node.leaf {
                break;
            }
            x = node.kids[i] as usize;
        }
        best.map(|(k, v)| (k, &*self.values[v as usize]))
    }

    /// Calls f on every record with lo <= key < hi, in ascending order.
    pub fn range<F: FnMut(u64, &[u8])>(&self, lo: u64, hi: u64, f: &mut F) {
        if lo < hi {
            self.range_node(self.root as usize, lo, hi, f);
        }
    }

    fn range_node<F: FnMut(u64, &[u8])>(&self, x: usize, lo: u64, hi: u64, f: &mut F) {
        let node = &self.nodes[x];
        let n = node.n as usize;
        let mut i = node.lower_bound(lo);
        loop {
            if !node.leaf {
                self.range_node(node.kids[i] as usize, lo, hi, f);
            }
            if i >= n || node.keys[i] >= hi {
                return;
            }
            f(node.keys[i], &self.values[node.vals[i] as usize]);
            i += 1;
        }
    }

    /// Calls f on every record in ascending order.
    pub fn for_each<F: FnMut(u64, &[u8])>(&self, f: &mut F) {
        self.each_node(self.root as usize, f);
    }

    fn each_node<F: FnMut(u64, &[u8])>(&self, x: usize, f: &mut F) {
        let node = &self.nodes[x];
        for i in 0..node.n as usize {
            if !node.leaf {
                self.each_node(node.kids[i] as usize, f);
            }
            f(node.keys[i], &self.values[node.vals[i] as usize]);
        }
        if !node.leaf {
            self.each_node(node.kids[node.n as usize] as usize, f);
        }
    }

    /// Verifies every structural invariant.
    pub fn check(&self) -> bool {
        let mut leaf_depth = None;
        let mut keys = 0;
        let mut nodes = 0;
        let root = &self.nodes[self.root as usize];
        if root.n == 0 && (!root.leaf || self.len != 0) {
            return false;
        }
        self.check_node(self.root as usize, true, None, None, 1, &mut leaf_depth, &mut keys, &mut nodes)
            && keys == self.len
            && nodes == self.node_count
    }

    #[allow(clippy::too_many_arguments)]
    fn check_node(
        &self,
        x: usize,
        is_root: bool,
        lo: Option<u64>,
        hi: Option<u64>,
        depth: usize,
        leaf_depth: &mut Option<usize>,
        keys: &mut usize,
        nodes: &mut usize,
    ) -> bool {
        let node = &self.nodes[x];
        let n = node.n as usize;
        *keys += n;
        *nodes += 1;
        if n > MAXK || (!is_root && n < MINK) {
            return false;
        }
        for i in 0..n {
            let k = node.keys[i];
            if i > 0 && node.keys[i - 1] >= k {
                return false;
            }
            if lo.is_some_and(|l| k <= l) || hi.is_some_and(|h| k >= h) {
                return false;
            }
        }
        if node.leaf {
            return match *leaf_depth {
                None => {
                    *leaf_depth = Some(depth);
                    true
                }
                Some(d) => d == depth,
            };
        }
        if n == 0 {
            return false;
        }
        (0..=n).all(|i| {
            let clo = if i == 0 { lo } else { Some(node.keys[i - 1]) };
            let chi = if i == n { hi } else { Some(node.keys[i]) };
            self.check_node(node.kids[i] as usize, false, clo, chi, depth + 1, leaf_depth, keys, nodes)
        })
    }
}
