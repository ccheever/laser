impl AncestorUndo {
    fn level(&mut self,tree:&mut SimpleTree,left:&mut usize,phase:u32)->bool{
        fn pack(k:NodeKey)->u64 {u64::from(k.index)|(u64::from(k.generation)<<32)}
        let next=if phase==3 {self.deps.next}else{self.keywords.next};
        let key=next.unwrap();
        let data=&mut self.cursor;
        if data[27]==0 {
            tree_proof(data,self.deps.old,self.deps.old_h);
            tree_proof(&mut data[11..],self.deps.new,self.deps.new_h);
            let KeywordWalk{old,new,..}=&self.keywords;
            data[22..26].copy_from_slice(&[old.items.into(),old.unread.into(),new.items.into(),new.unread.into()]);
        }
        let mut m=slot_image(&tree.directory,key.index);
        let job=alloc::rc::Rc::as_ptr(&tree.heap).addr() as u64;
        m[1]=1;
        #[cfg(test)]
        if phase==3 {tree.dependency_visits+=1}else{tree.keyword_visits+=1}
        let n=tree.node_mut(key);
        m[26]=u64::from(n.parent.is_some());
        m[49..54].copy_from_slice(&[n.keyword_children.items.into(),n.keyword_children.unread.into(),
            n.style.display as u64,n.style.position as u64,u64::from(n.style.flex_item_keywords!=FlexItemKeywords::default())]);
        tree_proof(&mut m[54..],n.deps,n.hints);
        assert!(tree_k::la_tree_ancestor_page(&mut m,data,job,pack(key),n.parent.map_or(0,pack),phase).unwrap());
        *left-=1;
        let next=match data[31] {
            1=>Some(NodeKey{index:data[26] as u32,generation:(data[26]>>32) as u32}),
            2=>None,
            _=>unreachable!(),
        };
        if phase==3 {
            n.deps=SubtreeDeps{percentage:[m[54],m[55]],calc:[m[56],m[57]],available_block:m[58],
                viewport:m[59],clearance:m[60],nan_lengths:m[61]};
            n.hints=SubtreeHints{unproven_natural_height:m[62],intrinsic_depends_on_block:m[63],node_flags:m[64] as u8};
            self.deps.next=next;
        }else{
            n.keyword_children=KeywordUses{items:m[49] as u32,unread:m[50] as u32};
            self.keywords.next=next;
        }
        true
    }
}
