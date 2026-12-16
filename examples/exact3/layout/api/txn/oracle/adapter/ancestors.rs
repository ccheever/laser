fn txn_proof(d:SubtreeDeps,h:SubtreeHints)->[u64;11] {
    [d.percentage[0],d.percentage[1],d.calc[0],d.calc[1],d.available_block,d.viewport,
     d.clearance,d.nan_lengths,h.unproven_natural_height,h.intrinsic_depends_on_block,h.node_flags.into()]
}
fn txn_load_proof(v:&[u64])->(SubtreeDeps,SubtreeHints) {
    (SubtreeDeps{percentage:[v[0],v[1]],calc:[v[2],v[3]],available_block:v[4],
        viewport:v[5],clearance:v[6],nan_lengths:v[7]},
     SubtreeHints{unproven_natural_height:v[8],intrinsic_depends_on_block:v[9],node_flags:v[10] as u8})
}
fn txn_parent(k:Option<NodeKey>)->u64 {k.map_or(0,|p|u64::from(p.index)+1)}
impl SimpleTree {
    // Project no more than the scheduler's charged prefix from either
    // typed chain. K determines how much of each prefix was consumed.
    fn txn_ancestors(&mut self,mut next:u64,limit:usize)->Vec<usize> {
        let mut path=Vec::with_capacity(limit);
        while next!=0 && path.len()<limit {
            let i=(next-1) as usize;
            let n=self.slots[i].1.as_ref().unwrap();
            let r=&mut self.directory[24+56*i..];
            r[2]=txn_parent(n.parent);
            r[25]=n.keyword_children.items.into();
            r[26]=n.keyword_children.unread.into();
            r[27]=n.style.display as u64;
            r[28]=n.style.position as u64;
            r[29]=(n.style.flex_item_keywords!=FlexItemKeywords::default()).into();
            r[30..41].copy_from_slice(&txn_proof(n.deps,n.hints));
            path.push(i);
            next=r[2];
        }
        path
    }
}
impl AncestorUndo {
    fn txn_propagate(&mut self,tree:&mut SimpleTree,left:&mut usize)->bool {
        if self.txn_saved.is_none() && self.deps.next.is_none() && self.keywords.next.is_none() {return true;}
        let mut image=self.txn_saved.take().unwrap_or_else(||{
            let mut w=Box::new([0;32]);
            w[0]=txn_parent(self.deps.next);
            w[1]=txn_parent(self.keywords.next);
            w[2]=self.keywords.old.items.into();
            w[3]=self.keywords.old.unread.into();
            w[4]=self.keywords.new.items.into();
            w[5]=self.keywords.new.unread.into();
            w[6..17].copy_from_slice(&txn_proof(self.deps.old,self.deps.old_h));
            w[17..28].copy_from_slice(&txn_proof(self.deps.new,self.deps.new_h));
            w
        });
        self.deps.next=None;
        self.keywords.next=None;
        tree.directory[0]=tree.turn.0;
        let deps=tree.txn_ancestors(image[0],*left);
        let keywords=tree.txn_ancestors(image[1],*left-deps.len());
        let result=txn_k::la_txn_ancestors(&mut tree.directory,&mut image[..],(*left).try_into().unwrap()).unwrap();
        assert_ne!(result,0);
        let used=*left-image[31] as usize;
        #[cfg(test)] {
            tree.dependency_visits+=deps.len();
            tree.keyword_visits+=used-deps.len();
        }
        for &i in &deps {
            let n=tree.slots[i].1.as_mut().unwrap();
            (n.deps,n.hints)=txn_load_proof(&tree.directory[54+56*i..]);
        }
        for &i in &keywords[..used-deps.len()] {
            let n=tree.slots[i].1.as_mut().unwrap();
            n.keyword_children.items=tree.directory[49+56*i] as u32;
            n.keyword_children.unread=tree.directory[50+56*i] as u32;
        }
        *left=image[31] as usize;
        if result==1 {self.txn_saved=Some(image);}
        result==2
    }
}
