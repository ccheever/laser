def install(src, folder, method):
    path=src/"style.rs"
    s=path.read_text()
    a=s.index("fn anonymous_style(")
    b=s.index("\n}",a)+2
    s=s[:a]+(folder/"anonymous.rs").read_text()+s[b:]
    start=s.index('impl SimpleTree {')
    s=method(s,"contains",start=start,body="""
        let slot=self.slots.get(key.index as usize);
        tree_k::la_tree_project_live(key.generation,slot.map_or(0,|v|v.0),
            slot.is_some_and(|v|v.1.is_some()),false).unwrap()""")
    for name in ['node','node_mut']:
        mutable=name=='node_mut'
        s=method(s,name,start=start,body=f"""
        let (g,n)=&{'mut' if mutable else ''} self.slots[key.index as usize];
        if !tree_k::la_tree_project_live(key.generation,*g,n.is_some(),{str(mutable).lower()}).unwrap() {{
            Self::invalid_node()
        }}
        n.as_deref{'_mut' if mutable else ''}().unwrap()""")
    s=method(s,'retire_slot',start=start,body="""
        let action=tree_k::la_tree_close_action(u32::from(!self.slots.is_empty()),
            self.slots.last().is_some_and(|p|p.1.is_some()),self.leaves.is_some(),false).unwrap();
        match action {
            0=>false,
            1|2=>{
                let (generation,_)=self.slots.pop().unwrap();
                self.directory[1]=self.slots.len() as u64;
                if action==2 {
                    self.leaves.as_mut().unwrap().set(NodeKey{index:tree_count(self.slots.len()),generation},None);
                }
                true
            },
            3=>self.leaves.as_mut().unwrap().retire_saved(),
            _=>unreachable!()
        }""")
    path.write_text(s)
    path=src/"style/tree.rs"
    s=path.read_text()
    s=s[:s.index('impl SimpleTree {')]+(folder/"reads.rs").read_text()+s[s.index('impl LayoutTree for SimpleTree'):]
    bodies={
        "check_subtree":"""
        let n=self.node(node);
        match tree_k::la_tree_check_request(node.generation,n.unsupported_boxes,n.deps.nan_lengths).unwrap() {
            0=>Ok(()),
            1=>match self.subtree_refusal(node) {
                Some(e)=>Err(e),
                None=>check_lengths(self.deps(node))
            },
            2=>Err(LayoutRefusal::InvalidLength(UnitDiagnostic::NanInput)),
            _=>unreachable!()
        }""",
        "has_unread_keywords":"self.k_read(root).v[13]!=0",
        "has_leaf_storage":"self.k_info().0[1]!=0",
        "mutations":"if self.k_info().1 {Some(self)}else{None}",
        "has_measured_leaf":"self.k_read(node).v[5]!=0",
        "leaf_source":"if self.k_read(node).v[12]==0 {None}else{self.leaves.as_ref()?.get(node)}",
        "children":"self.k_read(k).children()",
        "parent":"""
        let p=self.k_read(k);
        match (p.parent,p.v[0]) { (false,_)=>None, (true,0)=>p.n.parent, _=>Some(k.owner()) }""",
        "style":"self.k_read(k).style()",
        "text_style":"&self.k_read(k).n.text_style",
        "paragraph_limit":"core::num::NonZeroU32::new(self.k_read(k).v[9].try_into().unwrap())",
        "text":"self.k_read(k).text()",
        "text_source":"""
        let p=self.k_read(k);
        (p.text(), (p.v[4]!=0).then_some(TextVersion(p.v[11])),self.text_identity.get_or_init(TextSourceId::default))""",
        "epoch":"Epoch(self.k_read(k).v[2])",
        "style_epoch":"Epoch(self.k_read(k).v[3])",
        "natural_gen":"Some(self.k_info().0[0])",
        "deps":"self.k_read(k).deps(self)",
        "hints":"self.k_read(k).hints()",
        "calc_table":"assert_eq!(self.k_info().0[2],self.calc.expressions.len() as u64); &self.calc",
        "node_info":"""
        let p=self.k_read(k);
        NodeInfo{style:p.style(),children:p.children(),deps:p.deps(self),hints:p.hints(),
            epoch:Epoch(p.v[2]),style_epoch:Epoch(p.v[3]),has_text:p.v[4]!=0,has_leaf:p.v[5]!=0}"""
    }
    for k,b in bodies.items():
        s=method(s,k,body=b,start=s.index("impl LayoutTree for SimpleTree"))
    path.write_text(s)
