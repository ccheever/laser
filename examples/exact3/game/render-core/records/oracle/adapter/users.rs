// Only retain backing and translate the host scope type. K owns allocation,
// node reuse, traversal and removal of last uses.
pub(crate) struct Users {
    tree: k::GDTree,
    nodes: Vec<u64>,
}

impl Users {
    pub(crate) fn new() -> Self {
        Self {
            tree: k::gd_tree(u32::MAX).unwrap(),
            nodes: Vec::new(),
        }
    }
    fn scope(sk: ScopeKey) -> u64 {
        sk.0.map_or(0, |v| u64::from(v.0) + 1)
    }
    pub(crate) fn get(&self, sk: ScopeKey) -> u32 {
        k::rc_user_get(&self.tree, &self.nodes, Self::scope(sk)).unwrap()
    }
    pub(crate) fn change(&mut self, sk: ScopeKey, count: u32, relative: bool, add: bool) {
        loop {
            let t = k::rc_user_change(
                &self.tree,
                &mut self.nodes,
                Self::scope(sk),
                count,
                relative,
                add,
            )
            .unwrap();
            match t.code {
                0 => {
                    self.tree = t;
                    return;
                }
                12 => self.nodes.resize(u32::try_from(t.old).unwrap() as usize, 0),
                _ => unreachable!(),
            }
        }
    }
    fn walk(&self) -> impl Iterator<Item = k::RcScopeUse> + '_ {
        let mut cursor = 0;
        std::iter::from_fn(move || {
            let r = k::rc_user_step(&self.tree, &self.nodes, cursor).unwrap();
            cursor = r.next;
            (r.count != 0).then_some(r)
        })
    }
    pub(crate) fn keys(&self) -> impl Iterator<Item = ScopeKey> + '_ {
        self.walk().map(|r| {
            ScopeKey(
                r.scope
                    .checked_sub(1)
                    .map(|v| exact_game_core::ViewId(v as u32)),
            )
        })
    }
    pub(crate) fn values(&self) -> impl Iterator<Item = u32> + '_ {
        self.walk().map(|r| r.count)
    }
    pub(crate) fn referenced(&self) -> bool {
        self.tree.len != 0
    }
}
