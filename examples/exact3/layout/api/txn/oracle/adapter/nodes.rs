// Typed views stay with the provider. The generated tickets address its
// shared heap, including across a suspension or reuse of a removed slot.
pub(crate) struct NodeFieldsSnapshot {
    ticket: [txn_k::LaFieldSave; 1],
    leaf: [txn_k::LaLeafSave; 1],
    tickets: [txn_k::LaNodeTicket; 1],
    transaction:u64, ordinal:u64,
    owner: TreeHeapOwner,
    refusal: Option<LayoutRefusal>,
}

impl NodeFieldsSnapshot {
    pub(crate) fn txn_discard(mut self) {
        let id = alloc::rc::Rc::as_ptr(&self.owner).addr() as u64;
        let mut heap = self.owner.borrow_mut();
        let key = self.ticket[0].styles.key;
        assert!(txn_k::la_txn_journal_take(id,self.transaction,self.ordinal,key.index,key.generation,
            0,true,&mut self.ticket,&mut self.leaf,&mut self.tickets).unwrap());
        let mut freed = [0; 3];
        assert!(txn_k::la_txn_finish_fields(&mut [], &mut heap.words, id, key.index,
            key.generation, true, &mut self.ticket, &mut freed).unwrap());
        for v in freed { if v != 0 { heap.views.remove(&v); } }
    }
}

pub(crate) struct RemovedNode {
    ticket: [txn_k::LaRemovedSave; 1],
    owner: TreeHeapOwner,
    node: Box<TreeNode>,
}

impl RemovedNode {
    pub(crate) fn key(&self) -> NodeKey {
        let k = self.ticket[0].key;
        NodeKey { index: k.index, generation: k.generation }
    }

    pub(crate) fn parent(&self) -> Option<NodeKey> { self.node.parent }

    pub(crate) fn index(&self) -> Option<usize> {
        self.parent().map(|_| self.ticket[0].ordinal as usize)
    }

    pub(crate) fn orphaned(&self) -> bool {
        self.ticket[0].progress == self.ticket[0].count
    }

    pub(crate) fn txn_discard(mut self) {
        // A partial removal can reach release only when retiring the
        // entire job, in which case the tree takes its heap down too.
        if self.orphaned() {
            let id = alloc::rc::Rc::as_ptr(&self.owner).addr() as u64;
            let mut heap = self.owner.borrow_mut();
            assert!(txn_k::la_txn_discard_removed(id, &mut heap.words, &mut self.ticket).unwrap());
        }
    }
}

impl SimpleTree {
    fn txn_row(&mut self, k: NodeKey, member: bool, saving: bool) {
        self.prepare_fields(k);
        let source = self.leaf_source(k).flatten().filter(|_| member);
        let ready = source.is_some();
        let final_height = source.is_some_and(|s| s.natural_block_is_final());
        let n = self.slots[k.index as usize].1.as_ref().unwrap();
        self.directory[0] = self.turn.0;
        let row = &mut self.directory[24 + k.index as usize * 56..];
        row[2] = n.parent.map_or(0, |p| u64::from(p.index) + 1);
        row[3] = n.epoch.0;
        row[4] = n.style_epoch.0;
        row[11] = n.paragraph_limit.map_or(0, |limit| limit.get().into());
        row[12] = u64::from(member) + u64::from(ready);
        row[13] = if ready && saving { self.leaves.as_ref().unwrap().txn_source() } else { 0 };
        row[14] = final_height.into();
        row[15] = n.refusal.is_some().into();
        row[16] = n.unsupported_boxes.into();
        row[18] = n.children.len() as u64;
    }

    fn txn_exchange(&mut self, k: NodeKey, mut snap: NodeFieldsSnapshot) {
        self.txn_row(k, self.node(k).has_leaf, false);
        let mut heap = self.heap.borrow_mut();
        let mut views = [0; 3];
        let id = self.directory[4];
        let depth=self.leaves.as_ref().map_or(0,|t|t.txn_depth());
        assert!(txn_k::la_txn_journal_take(id,snap.transaction,snap.ordinal,k.index,k.generation,
            depth,false,&mut snap.ticket,&mut snap.leaf,&mut snap.tickets).unwrap());
        assert!(txn_k::la_txn_finish_fields(&mut self.directory, &mut heap.words, id,
            k.index, k.generation, false, &mut snap.ticket, &mut views).unwrap());
        let n = self.slots[k.index as usize].1.as_mut().unwrap();
        for v in views {
            match v {
                0 => (),
                u32::MAX => n.text = None,
                _ => match heap.views.remove(&v).unwrap() {
                    TreeView::Box(x) => n.style = x,
                    TreeView::Style(x) => n.text_style = x,
                    TreeView::Text(x) => n.text = Some(x),
                }
            }
        }
        let row = &self.directory[24 + k.index as usize * 56..];
        n.epoch = Epoch(row[3]);
        n.style_epoch = Epoch(row[4]);
        n.paragraph_limit = core::num::NonZeroU32::new(row[11] as u32);
        n.has_leaf = row[12] != 0;
        n.refusal = (row[15] != 0).then(|| Box::new(snap.refusal.unwrap()));
        n.unsupported_boxes = row[16].try_into().unwrap();
        n.anonymous = core::cell::OnceCell::new();
    }

    fn txn_children(&mut self, removed: &mut RemovedNode, restore: bool) -> core::ops::Range<usize> {
        let span = txn_k::la_txn_child_span(&mut removed.ticket, restore).unwrap();
        let range = span as u32 as usize..(span >> 32) as usize;
        let keys = &removed.node.children[range.clone()];
        let mut batch = [0u64; 64];
        for (&k, word) in keys.iter().zip(&mut batch) {
            let n = self.slots[k.index as usize].1.as_ref().unwrap();
            *word = u64::from(k.index) | (u64::from(k.generation) << 32);
            let row = &mut self.directory[24 + k.index as usize * 56..];
            row[2] = n.parent.map_or(0, |p| u64::from(p.index) + 1);
            row[3] = n.epoch.0;
            row[22..25].copy_from_slice(&n.ordinal.txn_words());
        }
        self.directory[0] = if restore { removed.ticket[0].key.turn } else { self.turn.0 };
        assert!(txn_k::la_txn_move_children(&mut self.directory, &mut self.heap.borrow_mut().words,
            &mut removed.ticket, restore, &batch[..keys.len()]).unwrap());
        let parent = removed.key();
        for &k in keys {
            let n = self.slots[k.index as usize].1.as_mut().unwrap();
            let row = &self.directory[24 + k.index as usize * 56..];
            n.parent = (row[2] != 0).then_some(parent);
            n.epoch = Epoch(row[3]);
            n.ordinal = order::Ordinal::txn_read(&row[22..25]);
        }
        range
    }
}
