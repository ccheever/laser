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
    u=u[:a]+(folder/"removed.rs").read_text()+(folder/"leaf.rs").read_text()+(folder/"ancestor.rs").read_text()
    u=u.replace("let has_leaf = save_leaf && self.leaves.as_mut().is_some_and(|table| table.save(k));",
       """let member=if save_leaf {
            self.leaves.as_mut().map_or(0,|table|{
                let state=leaf_state(table.get(k));
                assert_eq!(table.save(k),state!=0);
                state
            })
        } else {0};""")
    assert "self.free." not in s+u
    style.write_text(s)
    undo.write_text(u)
