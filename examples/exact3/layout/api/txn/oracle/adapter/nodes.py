"""Convert the pinned tree's typed views to the shared journal ABI."""
from pathlib import Path
from workspace import method

def install(src):
    from runpy import run_path
    tree=Path(__file__).resolve().parents[3]/"tree/oracle/adapter"
    stock=(src/"style/undo.rs").read_text()
    run_path(str(tree/"directory.py"))["install"](src,tree,method)
    run_path(str(tree/"holds.py"))["install"](src,tree)
    # Keep the producer's live typed views and writes. Replace its
    # style-only snapshot transport with the published field ticket.
    path=src/"style.rs"
    s=path.read_text()
    s=s[:s.index("struct HeldFields {")]+s[s.index("impl SimpleTree {",s.index("struct HeldFields {")):]
    s=s[:s.index("    fn capture_fields(")]+s[s.index("    fn unlink_field("):]
    s=s.replace("        self.detach_views(k);", """        self.directory[24+k.index as usize*56+18]=self.node(k).children.len() as u64;
        self.detach_views(k);""")
    path.write_text(s.replace("tree_k::","txn_k::").replace("tree_count(i+1)","u32::try_from(i+1).unwrap()"))
    path=src/"style/state.rs"
    path.write_text(path.read_text().replace("self.free);","self.free_keys());"))
    with (src/"style/order.rs").open("a") as f:
        f.write("""
impl Ordinal {
    pub(super) fn txn_words(self) -> [u64; 3] {
        [self.at.into(), self.length.into(), self.offset.into()]
    }
    pub(super) fn txn_read(v: &[u64]) -> Self {
        Self { at: v[0].try_into().unwrap(), length: v[1].try_into().unwrap(),
            offset: v[2].try_into().unwrap() }
    }
}
""")
    path=src/"style/undo.rs"
    # directory.py also installs a standalone removal adapter. Keep
    # the transaction producer and its own K journal for this suffix.
    marker="    pub(crate) fn remove_one_capturing("
    s=path.read_text().split(marker)[0]+stock[stock.index(marker):stock.index("pub(crate) struct NodeFieldsSnapshot {")]
    s=s.replace("        self.free.push(k.index);\n","")
    s=s.replace("fn snapshot_fields(&mut self, k: NodeKey, ordinal:u64)", "fn snapshot_fields(&mut self, k: NodeKey, transaction:u64, ordinal:u64)")
    s=method(s,"snapshot_fields",body="""
        self.journal_leaves();
        let member=self.leaves.as_ref().is_some_and(|t|t.get(k).is_some());
        self.txn_row(k,member,false);
        // A field save reserves the current depth. A removal has
        // already pushed its source when it projects the directory.
        let row=24+56*k.index as usize;
        if self.directory[row+12]==2 {
            self.directory[row+13]=self.leaves.as_ref().unwrap().txn_depth().into();
        }
        let mut ticket=[txn_k::LaFieldSave::default()];
        let mut leaf=[txn_k::LaLeafSave::default()];
        let mut tickets=[txn_k::LaNodeTicket::default()];
        let mut empty=[0u64];
        let mut refs=[0u32];
        let (stack,counts)=match self.leaves.as_mut() {
            Some(t)=>t.txn_reserve(k),
            None=>(&mut empty[..],&mut refs[..]),
        };
        assert!(txn_k::la_txn_journal_push(&self.directory,&mut self.heap.borrow_mut().words,
            k.index,k.generation,transaction,ordinal,stack,counts,&mut ticket,&mut leaf,&mut tickets).unwrap());
        NodeFieldsSnapshot { ticket, leaf, tickets, transaction, ordinal, owner:self.heap.clone(),
            refusal:self.node(k).refusal.as_deref().copied() }
    """)
    start=s.index("        if let Some(table)",s.index("fn restore_fields"))
    s=s[:start]+"""
        self.journal_leaves();
        self.txn_exchange(k, snap);
        let member = self.node(k).has_leaf;
        if let Some(table) = &mut self.leaves { table.restore(k, member); }
"""+s[s.index("        self.refresh_node_flags",start):]
    start=s.index("        let has_leaf = save_leaf",s.index("fn remove_one_capturing"))
    s=s[:start]+"""
        self.journal_leaves();
        let member = save_leaf && self.leaves.as_mut().is_some_and(|table| table.save(k));
        self.txn_row(k, member, true);
        self.directory[24 + k.index as usize * 56 + 2] = parent.map_or(0, |p| u64::from(p.index)+1);
        let mut ticket = [txn_k::LaRemovedSave::default()];
        {
            let mut heap = self.heap.borrow_mut();
            let h = &mut heap.words;
            let need = h[0] as usize + 60 + 5*self.node(k).children.len();
            if h.len() < need { h.resize(need, 0); }
            assert!(txn_k::la_txn_bind_removed(&mut self.directory, h, k.index, k.generation,
                index.map_or(u32::MAX, |n| n.try_into().unwrap()), parent_epoch.map_or(0, |e| e.0),
                &mut ticket).unwrap(), "node generation exhausted");
        }
        if let Some(table) = &mut self.leaves { table.set(k, None); }
        let slot = &mut self.slots[k.index as usize];
        let mut node = slot.1.take().unwrap();
        slot.0 = self.directory[24 + k.index as usize * 56] as u32;
"""+s[s.index("        node.parent = parent;",start):]
    start=s.index("        RemovedNode {",start)
    s=s[:start]+"        RemovedNode { ticket, owner: self.heap.clone(), node }\n"+s[s.index("    }\n    /// Leaves",start):]
    s=s.replace("fn orphan_children<'a>(", "fn orphan_children(")
    s=method(s,"orphan_children",body="""
        let range = self.txn_children(removed, false);
        &removed.node.children[range]
    """).replace("fn orphan_children(", "fn orphan_children<'a>(")
    s=method(s,"restore_children",body="""
        self.txn_children(removed, true);
        removed.ticket[0].progress != 0
    """)
    s=method(s,"restore_removed",body="""
        let key=removed.key();
        let parent=removed.parent();
        let mut removed=removed;
        let room=parent.map_or(0,|p| {
            let v=&mut self.node_mut(p).children;
            v.reserve(1);
            (v.len()+1).try_into().unwrap()
        });
        let mut place=[0;2];
        self.directory[0]=removed.ticket[0].key.turn;
        assert!(txn_k::la_txn_reinstate(&mut self.directory,&mut self.heap.borrow_mut().words,
            &mut removed.ticket,parent.map_or(0,|p|u64::from(p.index)+1),room,&mut place).unwrap());
        let member=self.directory[24+key.index as usize*56+12]!=0;
        self.slots[key.index as usize]=(key.generation,Some(removed.node));
        self.journal_leaves();
        if let Some(table)=&mut self.leaves {table.restore(key,member);}
        self.node_mut(key).has_leaf=member;
        if let Some(p)=parent {
            self.undo_attach(key,(p,place[0] as usize),walk);
            self.node_mut(p).epoch=Epoch(place[1]);
        }
        self.bump_natural_gen();
    """)
    s=s.replace("pub(crate) struct AncestorUndo {","pub(crate) struct AncestorUndo { txn_saved: Option<Box<[u64;32]>>,")
    s=s.replace("self.bitmap.is_some()","self.txn_saved.is_some() || self.bitmap.is_some()",1)
    s=change_walk(s)
    s+=Path(__file__).with_name("ancestors.rs").read_text()
    # The source index is the depth already assigned by the K leaf provider.
    leaf=src/"leaf.rs"
    leaf.write_text(leaf.read_text().replace("pub(crate) trait LeafTable {",
        """pub(crate) trait LeafTable {
            fn txn_source(&self)->u64 {0}
            fn txn_depth(&self)->u32 {0}
            fn txn_reserve(&mut self,_:NodeKey)->(&mut [u64],&mut [u32]) {unreachable!()}"""))
    s+=(tree/"leaf.rs").read_text().replace("impl crate::leaf::LeafTable for JournalLeaves {",
        """impl crate::leaf::LeafTable for JournalLeaves {
    fn txn_depth(&self)->u32 {self.stack[0].try_into().unwrap()}
    fn txn_reserve(&mut self,k:NodeKey)->(&mut [u64],&mut [u32]) {
        let i=self.stack[0] as usize;
        if self.stack.len()<5+4*i {
            self.stack.resize(5+4*i,0);
            self.refs.resize(i+2,0);
            self.views.push(None);
        }
        self.views[i]=self.provider.get(k).flatten().cloned();
        (&mut self.stack,&mut self.refs)
    }
    fn txn_source(&self)->u64 {
        let depth=self.stack[0] as usize;
        self.stack[4*depth-1]
    }""")
    path.write_text(s.replace("tree_k::","txn_k::")+Path(__file__).with_name("nodes.rs").read_text())
    path=src/"incremental.rs"
    s=path.read_text().replace("removed.index)", "removed.index())").replace("let key = removed.key;","let key = removed.key();")
    s=s.replace("pub(crate) struct TxnState {","pub(crate) struct TxnState { txn_token: Option<Box<u8>>,")
    s=s.replace("self.state.txn.active = true;", "self.state.txn.txn_token=Some(Box::new(0)); self.state.txn.active = true;")
    s=s.replace("self.tree.snapshot_fields(key,self.state.txn.undo.len() as u64)", "self.tree.snapshot_fields(key,core::ptr::from_ref(self.state.txn.txn_token.as_deref().unwrap()).addr() as u64,self.state.txn.undo.len() as u64)")
    start=s.index("            self.state.caches.remove(&key);",s.index("fn txn_remove_step"))
    path.write_text(s[:start]+"            removed.txn_discard();\n"+s[start:])
    path=src/"incremental/state.rs"
    path.write_text(path.read_text().replace("let TxnState {","let TxnState { txn_token: _,"))

def change_walk(s):
    a=s.index("            && tree.advance_deps(&mut self.deps, left)")
    b=s.index("\n    }",a)
    return s[:a]+"            && self.txn_propagate(tree,left)"+s[b:]
