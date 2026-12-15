#[derive(Default)]
struct MeasuredLeaves {
    meta: Vec<u64>,
    pool: Vec<u64>,
    links: Vec<u64>,
    undo: Vec<u64>,
    // Opaque callbacks live on this side of the ABI. K assigns all indices.
    entries: Vec<Option<Source>>,
    saved: Vec<Option<Source>>,
}
fn leaf_index(word: u64) -> usize {
    usize::try_from(word & u64::from(u32::MAX)).unwrap()
}
impl MeasuredLeaves {
    fn edit(&mut self, op: u32, node: NodeKey, keep: usize) -> [u64; 3] {
        let mut d = [0; 3];
        loop {
            let code = leaf_k::la_leaf_table_edit(
                &mut self.meta,
                &mut self.pool,
                &mut self.links,
                &mut self.undo,
                &mut d,
                op,
                node.index,
                node.generation,
                u64::try_from(keep).unwrap(),
            )
            .unwrap();
            let need = leaf_index(code);
            match code >> 32 {
                0 => return d,
                2 => self.meta.resize(need, 0),
                3 => self.pool.resize(need, 0),
                6 => {
                    self.links.resize(need, 0);
                    self.entries.resize(need - 3, None);
                }
                7 => {
                    // Lend the actual callback capacity for the keep comparison.
                    self.saved.resize(need, None);
                    self.saved.resize(self.saved.capacity(), None);
                    self.undo.resize(self.saved.len(), 0);
                }
                8 => panic!("saved measured leaf"),
                _ => panic!("leaf storage refusal {code}"),
            }
        }
    }
}
impl LeafTable for MeasuredLeaves {
    fn get(&self, node: NodeKey) -> Option<Option<&Source>> {
        let p = leaf_k::la_simple_tree_measured_leaf(
            &self.meta,
            &self.pool,
            &self.links,
            node.index,
            node.generation,
        )
        .unwrap();
        match p >> 32 {
            0 => None,
            1 => Some(Some(self.entries[leaf_index(p)].as_ref().unwrap())),
            2 => Some(None),
            _ => unreachable!(),
        }
    }
    fn set(&mut self, node: NodeKey, entry: Option<Option<Source>>) {
        let d = self.edit(
            match entry {
                None => 2,
                Some(None) => 7,
                Some(Some(_)) => 1,
            },
            node,
            0,
        );
        if d[0] != 0 {
            self.entries[leaf_index(d[0])] = entry.flatten();
        }
    }
    fn save(&mut self, node: NodeKey) -> bool {
        let d = self.edit(3, node, 0);
        if d[0] == 0 {
            return false;
        }
        self.saved[usize::try_from(d[1]).unwrap()] = self.entries[leaf_index(d[0])].clone();
        true
    }
    fn restore(&mut self, node: NodeKey, was_present: bool) {
        if !was_present {
            return self.set(node, None);
        }
        let d = self.edit(4, node, 0);
        self.entries[leaf_index(d[0])] = self.saved[usize::try_from(d[1]).unwrap()].take();
    }
    fn retire_saved(&mut self) -> bool {
        let d = self.edit(5, NodeKey::default(), 0);
        if d[0] == 0 {
            return false;
        }
        self.saved[leaf_index(d[0])] = None;
        true
    }
    fn clear_saved(&mut self, keep: usize) {
        let d = self.edit(6, NodeKey::default(), keep);
        if d[1] != 0 {
            self.saved = Vec::new();
            self.undo = Vec::new();
        } else {
            self.saved[..usize::try_from(d[0]).unwrap()].fill(None);
        }
    }
}
fn source_tag(v: Option<Option<&Source>>, read_final: bool) -> u64 {
    match v {
        None => 0,
        Some(None) => 1,
        Some(Some(s)) => 2 + u64::from(read_final && s.natural_block_is_final()),
    }
}
impl SimpleTree {
    fn leaf_post_input(
        &self,
        node: NodeKey,
        at: Epoch,
        epoch: Epoch,
        source: Option<&Source>,
        read_final: bool,
        local: bool,
    ) -> [u64; 7] {
        let old = self.leaves.as_ref().and_then(|t| t.get(node));
        let same = old
            .flatten()
            .zip(source)
            .is_some_and(|(x, y)| Rc::ptr_eq(x, y));
        [
            5,
            source_tag(old, read_final),
            source_tag(source.map(Some), read_final),
            same as u64,
            at.0,
            epoch.0,
            local as u64,
        ]
    }
    #[cfg(debug_assertions)]
    pub(crate) fn has_source(&self, node: NodeKey, source: Option<&Source>) -> bool {
        call(&self.leaf_post_input(node, Epoch(0), Epoch(0), source, false, false))[10] != 0
    }
    fn post_leaf(
        &mut self,
        node: NodeKey,
        at: Epoch,
        source: Option<Source>,
        local: bool,
    ) -> Result<bool, LeafSuperseded> {
        if leaf_k::la_leaf_post_guard(self.contains(node)).unwrap() != 0 {
            panic!("measured leaf requires a live node");
        }
        // Ask K about identity and staleness before touching either callback.
        let epoch = self.epoch(node);
        let d = call(&self.leaf_post_input(node, at, epoch, source.as_ref(), false, local));
        if d[0] != 0 {
            return Err(LeafSuperseded);
        }
        if d[1] != 0 {
            let d = call(&self.leaf_post_input(node, at, epoch, source.as_ref(), true, local));
            self.leaves
                .get_or_insert_with(|| Box::<MeasuredLeaves>::default())
                .set(node, source.map(Some));
            self.set_node_has_leaf(node, d[7] != 0);
            self.refresh_node_flags(node, None);
            if d[4] != 0 {
                self.bump_natural_gen();
            }
            if d[5] != 0 {
                let deps = |available_block| SubtreeDeps {
                    available_block,
                    ..Default::default()
                };
                let hints = |unproven_natural_height| SubtreeHints {
                    unproven_natural_height,
                    ..Default::default()
                };
                self.adjust(Some(node), deps(d[6]), deps(d[7]), hints(d[8]), hints(d[9]));
            }
            if d[2] != 0 {
                self.touch_local(node)
            } else {
                self.touch(node)
            }
        }
        Ok(d[3] != 0)
    }
    pub fn set_measured_leaf(
        &mut self,
        node: NodeKey,
        measured_at: Epoch,
        source: Option<Source>,
    ) -> Result<(), LeafSuperseded> {
        self.post_leaf(node, measured_at, source, false).map(|_| ())
    }
    pub fn replace_measured_leaf_local(&mut self, node: NodeKey, source: Option<Source>) -> bool {
        self.post_leaf(node, Epoch(0), source, true).unwrap()
    }
    pub fn measured_leaf(&self, node: NodeKey) -> Option<&Source> {
        self.leaves.as_ref()?.get(node)?
    }
}
