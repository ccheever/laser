"""Replace slot state transitions in both Rust entry paths."""
def install(src, folder, method):
    style=src/"style.rs"
    undo=src/"style/undo.rs"
    s=style.read_text().replace("free: Vec<u32>,","directory: Vec<u64>,")
    s=s.replace("let overflow = Overflow::computed_pair(style.overflow);","""
    let axes=[Overflow::Visible,Overflow::Hidden,Overflow::Clip,Overflow::Scroll,Overflow::Auto];
    let packed=tree_k::la_tree_overflow(style.overflow[0] as u32,style.overflow[1] as u32).unwrap();
    assert_eq!(packed>>16,1);
    let overflow=[axes[(packed&255) as usize],axes[((packed>>8)&255) as usize]];""")
    u=undo.read_text()
    def issue(text):
        a=text.index("        let index = self.free.pop()")
        b=text.index("        if let Some(p) = parent",a)
        return text[:a]+"        let key=self.install_node(n);\n"+text[b:]
    s=issue(s)
    u=issue(u)
    a=s.index("            let slot = &mut self.slots[key.index")
    b=s.index("            if let Some(removed)",a)
    s=s[:a]+"            pending.extend(self.take_node(key,false,false).0.children);\n"+s[b:]
    s+=(folder/"directory.rs").read_text()
    a=u.index("        let slot = &mut self.slots[k.index")
    b=u.index("        for &c in &children",a)
    u=u[:a]+"        let children=self.take_node(k,false,false).0.children;\n"+u[b:]
    u=u.replace("        self.free.push(k.index);\n","")
    u=method(u,"undo_insert",body="""
        self.undo_detach(k,walk);
        if let Some(table)=&mut self.leaves {table.set(k,None)}
        self.take_node(k,true,grew_slots);
        self.bump_natural_gen();""")
    u=method(u,"will_grow_slots",body="self.directory.get(2).copied().unwrap_or(0)==0")
    u=method(u,"slot_count",body="self.directory.get(1).copied().unwrap_or(0) as usize")
    a=u.index("        let slot = &mut self.slots[k.index")
    b=u.index("        // Its children",a)
    u=u[:a]+"        let (mut node,row)=self.take_node(k,false,false);\n"+u[b:]
    u=u.replace("        RemovedNode {\n            key: k,", "        RemovedNode {\n            row, key: k,")
    u=u.replace("pub(crate) struct RemovedNode {","pub(crate) struct RemovedNode {\n    row: [u64;56],")
    a=u.index("        let popped = self.free.pop()")
    b=u.index("        if let Some(table)",a)
    u=u[:a]+"""        let mut row=removed.row;
        assert!(tree_k::la_tree_reinstate(&mut self.directory, removed.key.index,removed.key.generation,&mut row).unwrap());
        let slot=&mut self.slots[removed.key.index as usize];
        *slot=(removed.key.generation,Some(removed.node));
"""+u[b:]
    assert "self.free." not in s+u
    style.write_text(s)
    undo.write_text(u)
