        let mut held=Some(snap);
        let mut prior=None;
        let mut done=0;
        loop {
            done=tree_k::la_tree_restore_request(done,self.leaves.is_some()).unwrap();
            match done {
                0=>return,
                1=>prior=Some((self.unsupported_boxes(k),self.parent(k),self.own_deps(k),
                    self.own_hints(k),self.node(k).keyword_uses())),
                2=>self.leaves.as_mut().unwrap().restore(k,held.as_ref().unwrap().has_leaf),
                3=>{
                    let saved=held.take().unwrap();
                    let n=self.node_mut(k);
                    let (before,after)=n.replace_refusal(saved.refusal);
                    n.unsupported_boxes=n.unsupported_boxes-before+after;
                    n.style=saved.style;
                    n.anonymous=core::cell::OnceCell::new();
                    n.text_style=saved.text_style;
                    n.text=saved.text;
                    n.paragraph_limit=saved.paragraph_limit;
                    n.epoch=saved.epoch;
                    n.style_epoch=saved.style_epoch;
                    n.has_leaf=saved.has_leaf;
                }
                4=>self.refresh_node_flags(k,None),
                5=>{
                    let (v,p,d,h,keywords)=prior.take().unwrap();
                    walk.refusal=RefusalWalk::new(p,v,self.unsupported_boxes(k)).with_child(k);
                    walk.deps=DependencyWalk::new(Some(k),d,self.own_deps(k),h,self.own_hints(k));
                    walk.keywords=KeywordWalk::new(p,keywords,self.node(k).keyword_uses());
                    self.bump_natural_gen()
                }
                _=>unreachable!()
            }
        }
