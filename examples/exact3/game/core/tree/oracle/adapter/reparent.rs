        let (c,p)=(bits(Some(child)),bits(parent));
        let before=links(self,child).parent;
        let old=bits(before);
        let (live,other)=(self.alive(child),parent.is_none_or(|e|self.alive(e)));
        let mut up=parent;
        loop {
            let result=k::gc_world_set_parent(c,p,old,bits(up),some(parent)|some(before)<<1|some(up)<<2,live,other,keep,
                self.hier.fault(HierFault::NoCycleCheck)).unwrap();
            match result.code {
                1=>return Err(ParentRefused::Dead(super::unpack(result.child))),
                2=>return Err(ParentRefused::ItsOwnParent(child)),
                3=>return Err(ParentRefused::Cycle{child,parent:parent.unwrap()}),
                6=>{up=links(self,up.unwrap()).parent;continue;}
                7=>return Ok(()),
                8=>{
                    let chain=&mut Vec::new();
                    let above=parent.map_or(ROOT,|e|frame_now(self,e,chain)).packed();
                    let world=frame_now(self,child,chain).packed();
                    let mut data=[0;10];
                    match k::gc_tree_keep(c,p,&world,&above,&mut data,super::flags(&self.hier)).unwrap() {
                        4=>return Err(ParentRefused::Singular{parent:parent.unwrap()}),
                        5=>return Err(ParentRefused::NotFinite{child}),
                        0=>self.store.insert(child,Transform(super::affine::pose(&data))),
                        _=>unreachable!(),
                    }
                }
                0=>{},
                _=>unreachable!(),
            }
            break;
        }
        splice(self,child,parent);
        let effect=k::gc_tree_changed(super::flags(&self.hier)).unwrap();
        if effect.moved!=0 {self.hier.reparented.push(child);}
        if effect.breaks!=0 {self.hier.breaks.get_mut().push(child);}
        Ok(())
