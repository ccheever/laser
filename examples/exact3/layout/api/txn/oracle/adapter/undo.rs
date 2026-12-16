// Flatten a borrowed tag and transfer its owned slots only when K asks.
// The tree and graph own these types. They never cross the ABI as pointers.
impl LayoutJob {
    fn txn_restore(&mut self, item: TxnUndo, walk: &mut AncestorUndo) {
        use TxnUndo::*;
        let mut insert = None;
        let mut fields = None;
        let mut movement = None;
        let mut removed_slot = None;
        let mut observation = None;
        let mut root = None;
        let mut header = None;
        let mut legacy = None;
        let mut parent = None;
        let mut epoch = None;
        let mut destination = None;
        let (tag,key) = match item {
            Insert{key,grew_slots,parent_epoch} => {
                insert=Some(grew_slots); parent=parent_epoch; (1,Some(key))
            }
            Fields{key,snapshot,parent_epoch} => {
                fields=Some(snapshot); parent=parent_epoch; (2,Some(key))
            }
            Epoch{key,old_epoch} => {epoch=Some(old_epoch); (3,Some(key))}
            Reparent{key,old_parent,old_index,old_parent_epoch,new_parent,new_parent_epoch} => {
                parent=old_parent.zip(old_parent_epoch);
                destination=Some((new_parent,new_parent_epoch));
                movement=Some((old_parent,old_index,old_parent_epoch));
                (4,Some(key))
            }
            Remove{removed,observed,accepted_root} => {
                let key=removed.key();
                removed_slot=Some(removed); observation=observed; root=accepted_root;
                (5,Some(key))
            }
            Observed{key,old} => {observation=old; (6,Some(key))}
            ObservedHeader{key,parent_epoch,parent_run} => {
                header=Some((parent_epoch,parent_run)); (7,Some(key))
            }
            AcceptedRoot{key,old} => {root=old; (8,Some(key))}
            PatchedLive{key,..} => (9,Some(key)),
            PatchedChain{key,..} => (10,Some(key)),
            AcceptedLegacy(old) => {legacy=old; (11,None)}
        };
        let mut program=txn_k::la_txn_undo_program(tag,parent.is_some(),observation.is_some(),root.is_some()).unwrap();
        while program!=0 {
            let op=program&255;
            program>>=8;
            match op {
                1 => self.tree.undo_insert(key.unwrap(),insert.take().unwrap(),walk),
                2 => self.state.bookmarks.txn_unmark(&self.state.arena,&key.unwrap()),
                3 => {
                    let (p,e)=parent.unwrap();
                    // A successful reattachment has already resolved its former parent.
                    if tag==4 {self.tree.set_epoch(p,e);}
                    else {self.restore_epoch_if_live(p,e);}
                }
                4 => {self.state.caches.remove(&key.unwrap());}
                5 => {self.state.leaf_memos.remove(&key.unwrap());}
                6 => self.state.arena.clear_natural(&key.unwrap()),
                7 => self.restore_root(key.unwrap(),root.take()),
                8 => self.tree.restore_fields(key.unwrap(),*fields.take().unwrap(),walk),
                9 => self.restore_epoch_if_live(key.unwrap(),epoch.unwrap()),
                10 => {
                    let (old_parent,old_index,old_parent_epoch)=movement.take().unwrap();
                    let key=key.unwrap();
                    if !self.tree.undo_reparent(key,old_parent.zip(old_index),walk) {
                        let (new_parent,new_parent_epoch)=destination.unwrap();
                        self.state.txn.undo.push(Reparent{key,old_parent,old_index,old_parent_epoch,new_parent,new_parent_epoch});
                        return;
                    }
                }
                11 => {let (p,e)=destination.unwrap(); self.restore_epoch_if_live(p,e);}
                12 => self.tree.restore_removed(*removed_slot.take().unwrap(),walk),
                13 => self.restore_observation(key.unwrap(),observation.take()),
                14 => if let Some(obs)=self.state.caches.observation_mut(&key.unwrap()) {
                    (obs.parent_epoch,obs.parent_run)=header.unwrap();
                    obs.pending_matched=0;
                }
                15 => {
                    if let Some(id)=self.state.accepted.take() {self.state.arena.release(id);}
                    self.state.accepted=legacy.take();
                }
                _ => unreachable!()
            }
        }
    }
}

impl LayoutJob {
    fn txn_order(tree: &SimpleTree, item: &TxnUndo) -> bool {
        let (tag,now,former,dest)=match item {
            TxnUndo::Insert{key,..} => (1,tree.parent(*key),None,None),
            TxnUndo::Reparent{key,old_parent,new_parent,..} => (4,tree.parent(*key),*old_parent,Some(*new_parent)),
            TxnUndo::Remove{removed,..} => (5,None,removed.parent(),None),
            _ => (0,None,None,None),
        };
        let action=txn_k::la_txn_order_parent(tag,now.is_some(),former.is_some()).unwrap();
        let p=match action { 0=>return false, 1=>now, 2=>former, 3=>dest, _=>unreachable!() };
        txn_k::la_txn_wide(tree.children(p.unwrap()).len().try_into().unwrap(),action==2).unwrap()
    }

    fn txn_patch(&mut self) -> bool {
        let (key,saved)=match self.state.txn.undo.last_mut() {
            Some(TxnUndo::PatchedLive{key,old}) => (*key,old.is_some()),
            Some(TxnUndo::PatchedChain{key,chain}) => {
                let (fragment,live)=self.state.patched_live.get_mut(key).unwrap();
                let request=txn_k::la_txn_patch_request(10,live.len().try_into().unwrap(),
                    chain.len().try_into().unwrap(),true).unwrap();
                if request==0 {return true;}
                assert_eq!(request as u32,4);
                let prefix=&chain[live.len()..(request>>32) as usize];
                let moved=self.state.patched_above.txn_links(*key,*fragment,true,prefix);
                live.extend_from_slice(&prefix[..moved]);
                return txn_k::la_txn_patch_request(10,live.len().try_into().unwrap(),
                    chain.len().try_into().unwrap(),true).unwrap()==0;
            }
            _ => return true,
        };
        loop {
            let n=self.state.patched_live.get(&key).map_or(0,|entry|entry.1.len());
            match txn_k::la_txn_patch_request(9,n.try_into().unwrap(),0,saved).unwrap() {
                1 => if !self.uncount_chain(key) {return false;},
                2 => {self.forget_patched(key); return true;}
                3 => {
                    self.forget_patched(key);
                    let slot=self.state.txn.undo.last_mut().unwrap();
                    let TxnUndo::PatchedLive{old,..}=slot else {unreachable!()};
                    let (id,chain)=old.take().unwrap();
                    self.state.patched_live.insert(key,(id,Vec::with_capacity(chain.len())));
                    *slot=TxnUndo::PatchedChain{key,chain};
                    return false;
                }
                _ => unreachable!()
            }
        }
    }

    fn txn_evict(&mut self,key:NodeKey) {
        let mut program=txn_k::la_txn_evict_program(self.state.patched_live.contains_key(&key)).unwrap();
        while program!=0 {
            match program&255 {
                4 => {self.state.caches.remove(&key);}
                5 => {self.state.leaf_memos.remove(&key);}
                6 => self.state.arena.clear_natural(&key),
                7 => self.restore_root(key,None),
                16 => self.forget_patched(key),
                _ => unreachable!()
            }
            program>>=8;
        }
    }
}
