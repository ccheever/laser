def install(src, folder, method):
    path=src/"style/admission.rs"
    s=path.read_text()
    bodies={
        "layout_refusal":"k_admission(self,text_style,tree_k::la_tree_classify(text.as_bytes()).unwrap())",
        "admission":"k_admission(self,text_style,text.map_or(0,|t|t as u32+1))",
        "classify":"""
        let v=tree_k::la_tree_classify_stored(self.bytes.as_bytes()).unwrap();
        #[cfg(test)]
        self.classified_parts.set((v>>32) as usize);
        k_class((v & 0xffff_ffff) as u32)""",
        "classify_part":"k_class(tree_k::la_tree_classify(part).unwrap())",
        "keyword_uses":"""
        let v=tree_k::la_tree_project_uses(self.style.display as u32,self.style.position as u32,
            self.style.flex_item_keywords!=FlexItemKeywords::default(),self.keyword_children.items,
            self.keyword_children.unread).unwrap();
        KeywordUses{items:(v & 0xffff_ffff) as u32,unread:(v>>32) as u32}""",
        "replace_refusal":"""
        let old=self.refusal.as_deref().copied();
        let action=tree_k::la_tree_project_replace(old.is_some(),refusal.is_some(),old==refusal).unwrap();
        if action&4!=0 {self.refusal=refusal.map(Box::new)}
        (action&1,(action>>1)&1)""",
        "unsupported_boxes":"""
        if k.is_anonymous_text() {
            return u32::from(self.style(k).admission(self.text_style(k),None).is_some());
        }
        let n=self.node(k);
        tree_k::la_tree_project_visible(n.style.display as u32,n.unsupported_boxes).unwrap()""",
        "subtree_refusal":"""
        if key.is_anonymous_text(){return self.style(key).admission(self.text_style(key),None)}
        let root=key;
        let mut next=0;
        loop {
            let n=self.node(key);
            match tree_k::la_tree_project_search(n.style.display as u32,n.unsupported_boxes,n.refusal.is_some(),
                n.refusing_children.words(),next,tree_count(n.children.len()),key==root).unwrap() {
                0xffffffff=>return None,
                0xfffffffe=>return n.refusal.as_deref().copied(),
                0xfffffffd=>{next=tree_count(self.child_index(key).unwrap()).checked_add(1).unwrap();key=n.parent.unwrap();},
                i=>{next=0;key=n.children[i as usize];}
            }
        }""",
        "pending_flag":"k_flag(tree_k::la_tree_project_walk(parent.is_some(),before,after,true).unwrap(),child)",
        "advance_refusal":"""
        loop {
            match tree_k::la_tree_refusal_request(walk.next.is_some(),walk.flag.is_some(),*left as u64).unwrap() {
                0=>return true,
                1=>{
                    let (child,flag)=walk.flag.unwrap();
                    let index=self.child_index(child).unwrap();
                    if !self.edit_refusal_flags(walk.next.unwrap(),|f|f.write_flag(index,flag,left)){return false}
                    walk.flag=None;
                }
                2=>{
                    let key=walk.next.unwrap();
                    #[cfg(test)]
                    {self.vertical_visits+=1;}
                    let n=self.node_mut(key);
                    let mut reply=[0];
                    let op=tree_k::la_tree_refusal_visit(n.unsupported_boxes,n.style.display as u32,
                        walk.old,walk.new,n.parent.is_some(),&mut reply).unwrap();
                    *left-=1;
                    n.unsupported_boxes=reply[0];
                    walk.next=if op==0 {None} else {n.parent};
                    walk.flag=k_flag(op,key);
                }
                3=>return false,
                _=>unreachable!()
            }
        }""",
    }
    for k,body in bodies.items():
        s=method(s,k,body=body)
    s=method(s,"new",body="""
        let op=tree_k::la_tree_project_walk(next.is_some(),old,new,false).unwrap();
        Self{next:if op==0{None}else{next},flag:None,old,new}""",start=s.index("impl RefusalWalk"))
    s=s.replace("#[cfg(test)]\nmod tests", (folder/"admission.rs").read_text()+"\n#[cfg(test)]\nmod tests")
    path.write_text(s)
