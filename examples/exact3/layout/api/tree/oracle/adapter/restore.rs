        let mut held=Some(snap);
        let mut prior=None;
        let mut done=0;
        loop {
            done=tree_k::la_tree_restore_request(done,self.leaves.is_some()).unwrap();
            match done {
                0=>return,
                1=>{
                    prior=Some((self.unsupported_boxes(k),self.parent(k),self.own_deps(k),
                        self.own_hints(k),self.node(k).keyword_uses()));
                    self.exchange_fields(k,&mut held.as_mut().unwrap().held);
                }
                2=>{
                    let member=self.node(k).has_leaf;
                    self.leaves.as_mut().unwrap().restore(k,member);
                }
                3=>drop(held.take().unwrap()),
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
