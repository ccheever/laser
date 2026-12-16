"""A stock transaction carries K holds, with typed views moved on write."""
import re

def install(src, folder):
    style=src/"style.rs"
    undo=src/"style/undo.rs"
    s=style.read_text().replace("directory: Vec<u64>,","directory: Vec<u64>,\n    heap: TreeHeapOwner, has_journal: bool,")
    s=s.replace("self.node_mut(key).text = text;","self.write_text_view(key,text);")
    u=undo.read_text()
    def moves(body):
        body,n=re.subn(r"node.style = style;\s*node.style_epoch = turn;",
                        "node.style_epoch=turn; self.write_box_view(k,style);",body)
        assert n==2
        return body.replace("n.text_style = alloc::rc::Rc::new(style);",
                            "self.write_style_view(k,alloc::rc::Rc::new(style));")
    s=moves(s)
    u=moves(u)
    a=u.index("        let has_leaf =",u.index("    pub(crate) fn snapshot_fields("))
    b=u.index("    /// Restore a node",a)
    u=u[:a]+"""        let held=self.capture_fields(k,ordinal);
        if let Some(table)=&mut self.leaves {assert_eq!(table.save(k),held.wire[13]!=0);}
        NodeFieldsSnapshot {held}
    }
"""+u[b:]
    style.write_text(s+(folder/"holds.rs").read_text())
    undo.write_text(u.replace("fn snapshot_fields(&mut self, k: NodeKey)", "fn snapshot_fields(&mut self, k: NodeKey, ordinal:u64)"))
    p=src/"incremental.rs"
    p.write_text(p.read_text().replace("self.tree.snapshot_fields(key)",
        "self.tree.snapshot_fields(key,self.state.txn.undo.len() as u64)").replace("self.state.txn.active = true;",
        "self.tree.new_journal(); self.state.txn.active = true;",1))
