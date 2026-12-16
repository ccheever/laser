// The generated range rows are published and retired by K. Users is
// the mutable object lent to the unmodified records consumer.
struct Held {
    tree: k::GDTree,
    nodes: Vec<u64>,
    ranges: Vec<k::RcPoseRange>,
    users: Vec<Option<Users>>,
}
impl Default for Held {
    fn default() -> Self {
        Self {
            tree: k::rc_index_new().unwrap(),
            nodes: Vec::new(),
            ranges: Vec::new(),
            users: Vec::new(),
        }
    }
}
impl Held {
    fn change(&mut self, range: &k::RcPoseRange, insert: bool) {
        if insert {
            let grant = k::rc_index_need(&self.tree).unwrap();
            assert_ne!(grant, u64::MAX);
            self.nodes.resize((grant >> 32) as usize, 0);
            self.ranges
                .resize(grant as u32 as usize, Default::default());
            self.users.resize_with(self.ranges.len(), || None);
        }
        self.tree =
            k::rc_storage_range(&self.tree, &mut self.nodes, &mut self.ranges, range, insert)
                .unwrap();
        assert_eq!(self.tree.code, 0);
        if insert || self.tree.found {
            self.users[self.tree.old as usize] = insert.then(Users::new);
        }
    }
    fn named(&mut self, wanted: &k::RcPoseRange) -> Option<&mut Users> {
        let id = k::rc_storage_named(&self.tree, &self.nodes, &mut self.ranges, wanted).unwrap();
        self.users.get_mut(id as usize)?.as_mut()
    }
}
