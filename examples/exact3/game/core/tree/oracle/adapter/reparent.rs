        let (c,p)=(bits(Some(child)),bits(parent));
        let old=bits(links(self,child).parent);
        let (live,other)=(self.alive(child),parent.is_none_or(|e|self.alive(e)));
        let mut up=parent;
        loop {
            let result=k::gc_world_set_parent(c,p,old,bits(up),live,other,keep,
                self.hier.fault(HierFault::NoCycleCheck)).unwrap();
            match result.code {
                1=>return Err(ParentRefused::Dead(entity(result.child).unwrap())),
                2=>return Err(ParentRefused::ItsOwnParent(child)),
                3=>return Err(ParentRefused::Cycle{child,parent:parent.unwrap()}),
                6=>{up=links(self,up.unwrap()).parent;continue;}
                7=>return Ok(()),
                8=>{
                    let chain=&mut Vec::new();
                    let above=parent.map_or(ROOT,|e|frame_now(self,e,chain)).affine();
                    let world=frame_now(self,child,chain).affine();
                    let inverse=above.inverse(&self.hier);
                    let local=inverse.mul(world).nearest(&self.hier);
                    let decision=k::gc_world_set_parent_keep_world(c,p,above.invertible(&self.hier),
                        inverse.finite(),finite(local),self.hier.fault(HierFault::FiniteUnderParentOnly),
                        self.hier.fault(HierFault::NoSingularCheck)).unwrap();
                    match decision.code {
                        4=>return Err(ParentRefused::Singular{parent:parent.unwrap()}),
                        5=>return Err(ParentRefused::NotFinite{child}),
                        0=>self.store.insert(child,Transform(local)),
                        _=>unreachable!(),
                    }
                }
                0=>{},
                _=>unreachable!(),
            }
            break;
        }
        splice(self,child,parent);
        if !self.hier.fault(HierFault::ReparentUnmarked) {self.hier.reparented.push(child);}
        self.hier.breaks.get_mut().push(child);
        Ok(())
