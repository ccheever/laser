"""Drive the stock transaction's row loans with the K undo cursor."""
def install(src, folder, method):
    p=src/"style/undo.rs"
    s=p.read_text().replace("impl AncestorUndo {","""impl AncestorUndo {
    fn request(&self,credit:bool)->u32 {
        tree_k::la_tree_undo_request(self.bitmap.is_some(),self.refusal.next.is_some(),
            self.deps.next.is_some(),self.keywords.next.is_some(),credit).unwrap()
    }""",1)
    s=method(s,"pending",body="self.request(true)!=0")
    s=method(s,"advance",body="""
        loop {
            let ready=match self.request(*left!=0) {
                0=>return true,
                1=>{
                    let (p,b)=self.bitmap.as_mut().unwrap();
                    if !tree.advance_bitmap(*p,b,left){return false}
                    self.bitmap=None;
                    true
                }
                2=>tree.advance_refusal(&mut self.refusal,left),
                3=>tree.advance_deps(&mut self.deps,left),
                4=>tree.advance_keywords(&mut self.keywords,left),
                5=>return false,
                _=>unreachable!()
            };
            if !ready{return false}
        }""")
    s=method(s,"undo_reparent",body="""
        let parent=self.parent(key);
        let tag=tree_k::la_tree_undo_place(parent.is_some(),former.is_some(),
            parent==former.map(|p|p.0)).unwrap();
        match tag {
            1=>{let (p,i)=former.unwrap();self.move_at(p,key,i,Some(walk))}
            2=>{
                let place=former.unwrap();
                self.node_mut(key).parent=Some(place.0);
                self.undo_attach(key,place,walk)
            }
            3|4=>self.undo_detach(key,walk),
            _=>unreachable!()
        }
        self.bump_natural_gen();
        tag!=3""")
    s=s.replace("let children = &removed.node.children[from..];\n        let children = &children[..children.len().min(64)];",
                """let end=tree_k::la_tree_orphan_end(tree_count(from),tree_count(removed.node.children.len())).unwrap();
        let children=&removed.node.children[from..end as usize];""")
    s=s.replace("for _ in 0..64 {","""let start=tree_k::la_tree_rewind_start(tree_count(removed.child_epochs.len())).unwrap();
        while removed.child_epochs.len()>start as usize {""")
    s=method(s,"restore_fields",body=(folder/"restore.rs").read_text())
    s=s.replace("        let has_leaf =", "        self.journal_leaves();\n        let has_leaf =")
    s=s.replace("        let mut held=Some(snap);","        self.journal_leaves();\n        let mut held=Some(snap);")
    s=s.replace("        let popped = self.free.pop()", "        self.journal_leaves();\n        let popped = self.free.pop()")
    p.write_text(s+(folder/"leaf.rs").read_text())
