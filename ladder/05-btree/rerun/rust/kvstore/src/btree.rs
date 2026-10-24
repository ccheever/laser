//! B-tree of minimum degree t = 4 (CLRS chapter 18), stored in an arena.
//! Values live in a separate slab and nodes refer to them by index, so
//! node moves and splits only shuffle small integers.

pub const T: usize = 4;
pub const MAX_KEYS: usize = 2 * T - 1; // 7
pub const MIN_KEYS: usize = T - 1; // 3

const NIL: u32 = u32::MAX;

#[derive(Default)]
pub struct Val {
    pub name: Box<str>,
    pub qty: i64,
    /// Tags joined with ','; empty when there are none.
    pub tags: Box<str>,
}

/// Two cache lines: keys and the count in the first, slots in the second.
#[derive(Clone, Copy)]
struct Node {
    keys: [u64; MAX_KEYS],
    n: u8,
    leaf: bool,
    kids: [u32; MAX_KEYS + 1],
    vals: [u32; MAX_KEYS],
}

impl Node {
    fn new(leaf: bool) -> Node {
        Node { n: 0, leaf, keys: [0; MAX_KEYS], vals: [NIL; MAX_KEYS], kids: [NIL; MAX_KEYS + 1] }
    }

    /// Index of the first key >= k (n if none).
    #[inline]
    fn lower_bound(&self, k: u64) -> usize {
        // Branch-free: keys are sorted, so the count of smaller keys is the index.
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
    vals: Vec<Val>,
    free_vals: Vec<u32>,
    root: u32,
    height: usize,
    node_count: usize,
    len: usize,
}

impl Tree {
    pub fn new() -> Tree {
        let mut t = Tree {
            nodes: Vec::new(),
            free_nodes: Vec::new(),
            vals: Vec::new(),
            free_vals: Vec::new(),
            root: 0,
            height: 1,
            node_count: 0,
            len: 0,
        };
        t.root = t.alloc_node(true);
        t
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn node_count(&self) -> usize {
        self.node_count
    }

    fn alloc_node(&mut self, leaf: bool) -> u32 {
        self.node_count += 1;
        match self.free_nodes.pop() {
            Some(i) => {
                self.nodes[i as usize] = Node::new(leaf);
                i
            }
            None => {
                self.nodes.push(Node::new(leaf));
                (self.nodes.len() - 1) as u32
            }
        }
    }

    fn free_node(&mut self, i: u32) {
        self.node_count -= 1;
        self.free_nodes.push(i);
    }

    fn alloc_val(&mut self, v: Val) -> u32 {
        match self.free_vals.pop() {
            Some(i) => {
                self.vals[i as usize] = v;
                i
            }
            None => {
                self.vals.push(v);
                (self.vals.len() - 1) as u32
            }
        }
    }

    fn free_val(&mut self, i: u32) {
        // Drop the strings now; keep the slot for reuse.
        self.vals[i as usize] = Val::default();
        self.free_vals.push(i);
    }

    fn find(&self, k: u64) -> Option<u32> {
        let mut x = self.root as usize;
        loop {
            let node = &self.nodes[x];
            let i = node.lower_bound(k);
            if i < node.n as usize && node.keys[i] == k {
                return Some(node.vals[i]);
            }
            if node.leaf {
                return None;
            }
            x = node.kids[i] as usize;
        }
    }

    pub fn get(&self, k: u64) -> Option<&Val> {
        self.find(k).map(|v| &self.vals[v as usize])
    }

    /// Insert or replace. Returns true if the key was newly inserted.
    pub fn put(&mut self, k: u64, v: Val) -> bool {
        if let Some(vi) = self.find(k) {
            self.vals[vi as usize] = v;
            return false;
        }
        let vi = self.alloc_val(v);
        self.insert(k, vi);
        true
    }

    /// B-TREE-INSERT of an absent key.
    fn insert(&mut self, k: u64, vi: u32) {
        let r = self.root;
        if self.nodes[r as usize].n as usize == MAX_KEYS {
            let s = self.alloc_node(false);
            self.nodes[s as usize].kids[0] = r;
            self.root = s;
            self.height += 1;
            self.split_child(s, 0);
        }
        let mut x = self.root as usize;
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
                self.len += 1;
                return;
            }
            let c = node.kids[i];
            if self.nodes[c as usize].n as usize == MAX_KEYS {
                self.split_child(x as u32, i);
                if k > self.nodes[x].keys[i] {
                    i += 1;
                }
            }
            x = self.nodes[x].kids[i] as usize;
        }
    }

    /// B-TREE-SPLIT-CHILD: x's full child i gives its median (index 3) to x.
    fn split_child(&mut self, x: u32, i: usize) {
        let y = self.nodes[x as usize].kids[i];
        let yn = self.nodes[y as usize];
        let z = self.alloc_node(yn.leaf);
        {
            let zn = &mut self.nodes[z as usize];
            zn.n = MIN_KEYS as u8;
            zn.keys[..MIN_KEYS].copy_from_slice(&yn.keys[T..]);
            zn.vals[..MIN_KEYS].copy_from_slice(&yn.vals[T..]);
            if !yn.leaf {
                zn.kids[..T].copy_from_slice(&yn.kids[T..]);
            }
        }
        self.nodes[y as usize].n = MIN_KEYS as u8;
        let xn = &mut self.nodes[x as usize];
        let n = xn.n as usize;
        xn.keys.copy_within(i..n, i + 1);
        xn.vals.copy_within(i..n, i + 1);
        xn.kids.copy_within(i + 1..n + 1, i + 2);
        xn.keys[i] = yn.keys[MIN_KEYS];
        xn.vals[i] = yn.vals[MIN_KEYS];
        xn.kids[i + 1] = z;
        xn.n += 1;
    }

    /// Remove k if present. Returns true if it was removed.
    pub fn del(&mut self, k: u64) -> bool {
        if self.find(k).is_none() {
            return false;
        }
        let vi = self.delete(k);
        self.free_val(vi);
        self.len -= 1;
        loop {
            let r = &self.nodes[self.root as usize];
            if r.n == 0 && !r.leaf {
                let old = self.root;
                self.root = r.kids[0];
                self.free_node(old);
                self.height -= 1;
            } else {
                break;
            }
        }
        true
    }

    /// B-TREE-DELETE of a key known to be present; returns the removed
    /// key's value slot.
    fn delete(&mut self, mut k: u64) -> u32 {
        let mut x = self.root as usize;
        let mut result: Option<u32> = None;
        loop {
            let node = self.nodes[x];
            let n = node.n as usize;
            let i = node.lower_bound(k);
            if i < n && node.keys[i] == k {
                if node.leaf {
                    // Case 1.
                    let xn = &mut self.nodes[x];
                    xn.keys.copy_within(i + 1..n, i);
                    xn.vals.copy_within(i + 1..n, i);
                    xn.n -= 1;
                    return result.unwrap_or(node.vals[i]);
                }
                let y = node.kids[i] as usize;
                let z = node.kids[i + 1] as usize;
                if self.nodes[y].n as usize >= T {
                    // Case 2a: predecessor.
                    let mut p = y;
                    while !self.nodes[p].leaf {
                        p = self.nodes[p].kids[self.nodes[p].n as usize] as usize;
                    }
                    let pn = &self.nodes[p];
                    let (pk, pv) = (pn.keys[pn.n as usize - 1], pn.vals[pn.n as usize - 1]);
                    result.get_or_insert(node.vals[i]);
                    self.nodes[x].keys[i] = pk;
                    self.nodes[x].vals[i] = pv;
                    k = pk;
                    x = y;
                } else if self.nodes[z].n as usize >= T {
                    // Case 2b: successor.
                    let mut s = z;
                    while !self.nodes[s].leaf {
                        s = self.nodes[s].kids[0] as usize;
                    }
                    let sn = &self.nodes[s];
                    let (sk, sv) = (sn.keys[0], sn.vals[0]);
                    result.get_or_insert(node.vals[i]);
                    self.nodes[x].keys[i] = sk;
                    self.nodes[x].vals[i] = sv;
                    k = sk;
                    x = z;
                } else {
                    // Case 2c: merge and continue in y.
                    self.merge(x, i);
                    x = y;
                }
            } else {
                debug_assert!(!node.leaf);
                let mut c = node.kids[i] as usize;
                if self.nodes[c].n as usize == MIN_KEYS {
                    if i > 0 && self.nodes[node.kids[i - 1] as usize].n as usize >= T {
                        self.rotate_from_left(x, i);
                    } else if i < n && self.nodes[node.kids[i + 1] as usize].n as usize >= T {
                        self.rotate_from_right(x, i);
                    } else if i > 0 {
                        self.merge(x, i - 1);
                        c = node.kids[i - 1] as usize;
                    } else {
                        self.merge(x, i);
                    }
                }
                x = c;
            }
        }
    }

    /// Merge x's child i+1 and separator i into child i.
    fn merge(&mut self, x: usize, i: usize) {
        let xn = self.nodes[x];
        let y = xn.kids[i] as usize;
        let z = xn.kids[i + 1];
        let zn = self.nodes[z as usize];
        let yn = &mut self.nodes[y];
        let yc = yn.n as usize;
        let zc = zn.n as usize;
        yn.keys[yc] = xn.keys[i];
        yn.vals[yc] = xn.vals[i];
        yn.keys[yc + 1..yc + 1 + zc].copy_from_slice(&zn.keys[..zc]);
        yn.vals[yc + 1..yc + 1 + zc].copy_from_slice(&zn.vals[..zc]);
        if !zn.leaf {
            yn.kids[yc + 1..yc + 2 + zc].copy_from_slice(&zn.kids[..zc + 1]);
        }
        yn.n = (yc + 1 + zc) as u8;
        let xm = &mut self.nodes[x];
        let n = xm.n as usize;
        xm.keys.copy_within(i + 1..n, i);
        xm.vals.copy_within(i + 1..n, i);
        xm.kids.copy_within(i + 2..n + 1, i + 1);
        xm.n -= 1;
        self.free_node(z);
    }

    /// Case 3a, left: separator i-1 moves down to the front of child i,
    /// the left sibling's last key moves up.
    fn rotate_from_left(&mut self, x: usize, i: usize) {
        let l = self.nodes[x].kids[i - 1] as usize;
        let c = self.nodes[x].kids[i] as usize;
        let ln = self.nodes[l];
        let ll = ln.n as usize;
        let (sk, sv) = (self.nodes[x].keys[i - 1], self.nodes[x].vals[i - 1]);
        {
            let cn = &mut self.nodes[c];
            let cc = cn.n as usize;
            cn.keys.copy_within(0..cc, 1);
            cn.vals.copy_within(0..cc, 1);
            if !cn.leaf {
                cn.kids.copy_within(0..cc + 1, 1);
                cn.kids[0] = ln.kids[ll];
            }
            cn.keys[0] = sk;
            cn.vals[0] = sv;
            cn.n += 1;
        }
        self.nodes[x].keys[i - 1] = ln.keys[ll - 1];
        self.nodes[x].vals[i - 1] = ln.vals[ll - 1];
        self.nodes[l].n -= 1;
    }

    /// Case 3a, right: separator i moves down to the end of child i,
    /// the right sibling's first key moves up.
    fn rotate_from_right(&mut self, x: usize, i: usize) {
        let c = self.nodes[x].kids[i] as usize;
        let r = self.nodes[x].kids[i + 1] as usize;
        let rn = self.nodes[r];
        let rc = rn.n as usize;
        let (sk, sv) = (self.nodes[x].keys[i], self.nodes[x].vals[i]);
        {
            let cn = &mut self.nodes[c];
            let cc = cn.n as usize;
            cn.keys[cc] = sk;
            cn.vals[cc] = sv;
            if !cn.leaf {
                cn.kids[cc + 1] = rn.kids[0];
            }
            cn.n += 1;
        }
        self.nodes[x].keys[i] = rn.keys[0];
        self.nodes[x].vals[i] = rn.vals[0];
        let rm = &mut self.nodes[r];
        rm.keys.copy_within(1..rc, 0);
        rm.vals.copy_within(1..rc, 0);
        if !rm.leaf {
            rm.kids.copy_within(1..rc + 1, 0);
        }
        rm.n -= 1;
    }

    /// Smallest key >= k with its value.
    pub fn lower_bound(&self, k: u64) -> Option<(u64, &Val)> {
        let mut best: Option<(u64, u32)> = None;
        let mut x = self.root as usize;
        loop {
            let node = &self.nodes[x];
            let i = node.lower_bound(k);
            if i < node.n as usize {
                if node.keys[i] == k {
                    return Some((k, &self.vals[node.vals[i] as usize]));
                }
                best = Some((node.keys[i], node.vals[i]));
            }
            if node.leaf {
                return best.map(|(k, v)| (k, &self.vals[v as usize]));
            }
            x = node.kids[i] as usize;
        }
    }

    /// Visit records with lo <= key < hi in ascending order.
    pub fn range<F: FnMut(u64, &Val)>(&self, lo: u64, hi: u64, f: &mut F) {
        if lo < hi {
            self.range_node(self.root as usize, lo, hi, f);
        }
    }

    fn range_node<F: FnMut(u64, &Val)>(&self, x: usize, lo: u64, hi: u64, f: &mut F) {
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
            f(node.keys[i], &self.vals[node.vals[i] as usize]);
            i += 1;
        }
    }

    pub fn for_each<F: FnMut(u64, &Val)>(&self, f: &mut F) {
        self.all_node(self.root as usize, f);
    }

    fn all_node<F: FnMut(u64, &Val)>(&self, x: usize, f: &mut F) {
        let node = &self.nodes[x];
        for i in 0..node.n as usize {
            if !node.leaf {
                self.all_node(node.kids[i] as usize, f);
            }
            f(node.keys[i], &self.vals[node.vals[i] as usize]);
        }
        if !node.leaf {
            self.all_node(node.kids[node.n as usize] as usize, f);
        }
    }

    /// Verify every structural invariant.
    pub fn check(&self) -> bool {
        let mut st = CheckState { keys: 0, nodes: 0, leaf_depth: None };
        let root = &self.nodes[self.root as usize];
        if root.n == 0 && !(root.leaf && self.len == 0) {
            return false;
        }
        self.check_node(self.root as usize, true, 1, None, None, &mut st)
            && st.keys == self.len
            && st.nodes == self.node_count
            && st.leaf_depth == Some(self.height)
    }

    fn check_node(
        &self,
        x: usize,
        is_root: bool,
        depth: usize,
        lo: Option<u64>,
        hi: Option<u64>,
        st: &mut CheckState,
    ) -> bool {
        let node = &self.nodes[x];
        let n = node.n as usize;
        st.nodes += 1;
        st.keys += n;
        if n > MAX_KEYS || (!is_root && n < MIN_KEYS) {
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
            match st.leaf_depth {
                None => st.leaf_depth = Some(depth),
                Some(d) if d != depth => return false,
                _ => {}
            }
            return true;
        }
        for i in 0..=n {
            if node.kids[i] == NIL {
                return false;
            }
            let clo = if i == 0 { lo } else { Some(node.keys[i - 1]) };
            let chi = if i == n { hi } else { Some(node.keys[i]) };
            if !self.check_node(node.kids[i] as usize, false, depth + 1, clo, chi, st) {
                return false;
            }
        }
        true
    }
}

struct CheckState {
    keys: usize,
    nodes: usize,
    leaf_depth: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn val(q: i64) -> Val {
        Val { name: "n".into(), qty: q, tags: "".into() }
    }

    #[test]
    fn random_ops_match_model_and_keep_invariants() {
        let mut seed: u64 = 0x9e3779b97f4a7c15;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for round in 0..20 {
            let range = [20u64, 200, 2000][round % 3];
            let mut t = Tree::new();
            let mut m = BTreeMap::new();
            for step in 0..20000 {
                let k = rnd() % range;
                let op = rnd() % 10;
                if op < 5 {
                    assert_eq!(t.put(k, val(step)), m.insert(k, step).is_none());
                } else if op < 9 {
                    assert_eq!(t.del(k), m.remove(&k).is_some());
                } else {
                    assert_eq!(t.get(k).map(|v| v.qty), m.get(&k).copied());
                    assert_eq!(t.lower_bound(k).map(|(k, _)| k), m.range(k..).next().map(|(k, _)| *k));
                }
                if step % 97 == 0 {
                    assert!(t.check(), "round {} step {}", round, step);
                    let mut got = Vec::new();
                    t.range(range / 4, range / 2, &mut |k, v| got.push((k, v.qty)));
                    let want: Vec<_> = m.range(range / 4..range / 2).map(|(k, v)| (*k, *v)).collect();
                    assert_eq!(got, want);
                }
            }
            while let Some((&k, _)) = m.iter().next() {
                m.remove(&k);
                assert!(t.del(k));
            }
            assert!(t.check());
            assert_eq!((t.height(), t.node_count(), t.len()), (1, 1, 0));
        }
    }
}
