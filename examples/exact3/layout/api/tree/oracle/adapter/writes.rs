
fn tree_proof(dst:&mut [u64],d:SubtreeDeps,h:SubtreeHints) {
    dst[..11].copy_from_slice(&[d.percentage[0],d.percentage[1],d.calc[0],d.calc[1],
        d.available_block,d.viewport,d.clearance,d.nan_lengths,h.unproven_natural_height,
        h.intrinsic_depends_on_block,u64::from(h.node_flags)]);
}
impl SimpleTree {
    fn tree_deps(&mut self,w:&mut DependencyWalk,left:&mut usize,mut crossed:Option<&mut Vec<NodeKey>>)->bool {
        let mut a=[0;33];
        tree_proof(&mut a,w.old,w.old_h);
        tree_proof(&mut a[11..],w.new,w.new_h);
        while let Some(k)=w.next {
            if *left==0{return false}
            *left-=1;
            #[cfg(test)]
            {self.dependency_visits+=1;}
            let n=self.node_mut(k);
            tree_proof(&mut a[22..],n.deps,n.hints);
            if tree_k::la_tree_project_deps(&mut a,true).unwrap()!=0 {
                if let Some(keys)=&mut crossed {keys.push(k)}
            }
            n.deps=SubtreeDeps{percentage:[a[22],a[23]],calc:[a[24],a[25]],available_block:a[26],
                viewport:a[27],clearance:a[28],nan_lengths:a[29]};
            n.hints=SubtreeHints{unproven_natural_height:a[30],intrinsic_depends_on_block:a[31],node_flags:a[32] as u8};
            w.next=n.parent;
        }
        true
    }
    fn tree_text(&mut self,k:NodeKey,text:String,mut crossed:Option<&mut Vec<NodeKey>>) {
        let was=!self.text(k).is_empty();
        let now=!text.is_empty();
        let mut bytes=Some(text);
        let (mut done,mut old,mut fresh)=(0,0,0);
        loop {
            done=tree_k::la_tree_text_request(done,was,now,crossed.is_some(),old,fresh).unwrap();
            match done {
                0=>return,
                1=>self.replace_text(k,bytes.take().unwrap()),
                2=>{
                    let hint=|v:bool|SubtreeHints{unproven_natural_height:u64::from(v),..Default::default()};
                    let mut w=DependencyWalk::new(Some(k),Default::default(),Default::default(),hint(was),hint(now));
                    let mut left=usize::MAX;
                    self.tree_deps(&mut w,&mut left,crossed.as_deref_mut());
                }
                3=>{
                    let n=self.node_mut(k);
                    (old,fresh)=n.replace_refusal(n.style.admission(&n.text_style,n.text_class()));
                    self.adjust_unsupported(Some(k),old,fresh);
                }
                4=>{
                    let mut next=self.parent(k);
                    while let Some(a)=next {
                        crossed.as_mut().unwrap().push(a);
                        next=self.parent(a);
                    }
                }
                5=>{
                    if crossed.is_some(){self.touch_local(k)}else{self.touch(k)}
                    self.bump_natural_gen();
                }
                _=>unreachable!()
            }
        }
    }
}

fn tree_count(value:usize)->u32 {
    assert!(tree_k::la_tree_count_fits(value as u64).unwrap(),"tree count exceeds u32");
    u32::try_from(value).unwrap()
}
