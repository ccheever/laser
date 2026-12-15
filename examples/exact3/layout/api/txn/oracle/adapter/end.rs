impl LayoutJob {
    fn txn_effects(&mut self, budget: &mut Budget, commit: bool, walk: &mut AncestorUndo) -> bool {
        let mut cursor = [budget.remaining, budget.spent, 0, 0];
        loop {
            let t = &mut self.state.txn;
            let pending = walk.pending();
            let action = txn_k::la_txn_end_poll(&mut cursor,commit,pending,false,
                !t.retiring.is_empty(),!t.removed_on_commit.is_empty(),!t.undo.is_empty(),
                !t.dirty.is_empty(),self.tree.leaves.is_some(),
                self.tree.calc.expressions.len()>t.calculations).unwrap();
            budget.remaining=cursor[0];
            budget.spent=cursor[1];
            match action {
                0 => return false,
                1 => assert!(self.retire_one(commit)),
                2 => {
                    let key=*t.removed_on_commit.last().unwrap();
                    if !self.uncount_chain(key) {continue;}
                    self.state.txn.removed_on_commit.pop();
                    self.state.caches.remove(&key);
                    self.state.leaf_memos.remove(&key);
                    self.state.arena.clear_natural(&key);
                    if let Some((s,_,f))=self.state.accepted_roots.remove(&key) {
                        self.state.arena.release_space(s);
                        self.state.arena.release(f);
                    }
                    self.forget_patched(key);
                }
                3 => t.undo.pop().unwrap().release(&self.state.arena),
                4 => {
                    if let Some(TxnUndo::Remove{removed,..}) = t.undo.last_mut() {
                        if self.tree.restore_children(removed) {continue;}
                    }
                    if !self.restore_patched() {continue;}
                    let item=self.state.txn.undo.last_mut().unwrap();
                    if Self::wide_order_undo(&self.tree,item) {
                        let ok=txn_k::la_txn_wide_credit(cursor[2],cursor[3]).unwrap();
                        cursor[2]=0;
                        if !ok {continue;}
                    }
                    let item=self.state.txn.undo.pop().unwrap();
                    self.undo_record(item,walk);
                }
                5 => { t.dirty.pop().unwrap(); }
                6 | 8 => {
                    if action==6 && self.tree.leaves.as_mut().unwrap().retire_saved() {continue;}
                    cursor[2]=0;
                    if self.drain_turn_releases() {self.finish_end(); return true;}
                }
                7 => { self.tree.calc.expressions.pop().unwrap(); }
                9 => {
                    let mut left=cursor[3] as usize;
                    if !walk.advance(&mut self.tree,&mut left) {cursor[2]=0;}
                    cursor[3]=left.try_into().unwrap();
                }
                _ => unreachable!()
            }
        }
    }
}
