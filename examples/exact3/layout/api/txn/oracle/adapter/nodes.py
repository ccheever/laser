"""Convert the pinned tree's typed views to the shared journal ABI."""
from pathlib import Path
from workspace import method

def install(src):
    from runpy import run_path
    tree=Path(__file__).resolve().parents[3]/"tree/oracle/adapter"
    run_path(str(tree/"directory.py"))["install"](src,tree,method)
    run_path(str(tree/"holds.py"))["install"](src,tree)
    # Keep the producer's live typed views and writes. Replace its
    # style-only snapshot transport with the published field ticket.
    path=src/"style.rs"
    s=path.read_text()
    s=s[:s.index("struct HeldFields {")]+s[s.index("impl SimpleTree {",s.index("struct HeldFields {")):]
    s=s[:s.index("    fn capture_fields(")]+s[s.index("    fn unlink_field("):]
    path.write_text(s.replace("tree_k::","txn_k::"))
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
    s=path.read_text().split("pub(crate) struct NodeFieldsSnapshot {")[0]
    s=method(s,"snapshot_fields",body="""
        self.journal_leaves();
        let member = self.leaves.as_mut().is_some_and(|table| table.save(k));
        self.txn_row(k, member);
        let mut ticket = [txn_k::LaFieldSave::default()];
        assert!(txn_k::la_txn_capture_fields(&self.directory, &mut self.heap.borrow_mut().words,
            k.index, k.generation, &mut ticket).unwrap());
        NodeFieldsSnapshot { ticket, owner: self.heap.clone(),
            refusal: self.node(k).refusal.as_deref().copied() }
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
        self.txn_row(k, member);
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
        let ticket=removed.ticket[0];
        let mut heap=self.heap.borrow_mut();
        let row=ticket.row as usize;
        let list=heap.words[row+17] as usize;
        let mut image=[0;56];
        image.copy_from_slice(&heap.words[row..row+56]);
        image[17]=0;
        assert!(txn_k::la_tree_reinstate(&mut self.directory,key.index,key.generation,&mut image).unwrap());
        drop(heap);
        let member=self.directory[24+key.index as usize*56+12]!=0;
        self.slots[key.index as usize]=(key.generation,Some(removed.node));
        self.journal_leaves();
        if let Some(table)=&mut self.leaves {table.restore(key,member);}
        self.node_mut(key).has_leaf=member;
        if let Some(p)=parent {
            self.undo_attach(key,(p,ticket.ordinal as usize),walk);
            self.node_mut(p).epoch=Epoch(ticket.parent_epoch);
        }
        self.bump_natural_gen();
    """)
    s+=(tree/"leaf.rs").read_text()
    path.write_text(s.replace("tree_k::","txn_k::")+Path(__file__).with_name("nodes.rs").read_text())
    path=src/"incremental.rs"
    s=path.read_text().replace("removed.index)", "removed.index())").replace("let key = removed.key;","let key = removed.key();")
    start=s.index("            self.state.caches.remove(&key);",s.index("fn txn_remove_step"))
    path.write_text(s[:start]+"            removed.txn_discard();\n"+s[start:])
