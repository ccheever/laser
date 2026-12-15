        let mut cursor=[0u32;2];
        let mut bytes=[0u8;80];
        loop {
            let index=cursor[0];
            let slot=self.slots.get(index as usize);
            let generation=slot.map_or(0,|p|p.0);
            let n=slot.and_then(|p|p.1.as_deref());
            let action=tree_k::la_tree_state_step(&mut cursor,&mut bytes,self.slots.len() as u32,
                generation,n.is_some(),n.map_or(0,|v|v.unsupported_boxes),
                n.map_or(0,|v|v.refusing_children.count() as u32)).unwrap();
            out.push_str(core::str::from_utf8(&bytes[..(action>>8) as usize]).unwrap());
            let key=NodeKey{index,generation};
            let _=match action&255 {
                0=>return,
                1=>continue,
                2=>write!(out,"{:?}",n.unwrap().parent),
                3=>write!(out,"{:?}",self.child_index(key)),
                4=>write!(out,"{:?}",n.unwrap().children),
                5=>write!(out,"{:?}",n.unwrap().epoch),
                6=>write!(out,"{:?}",n.unwrap().style_epoch),
                7=>write!(out,"{:?}",n.unwrap().deps),
                8=>write!(out,"{:?}",n.unwrap().keyword_children),
                9=>write!(out,"{:?}",n.unwrap().refusal),
                10=>write!(out,"{:?}",n.unwrap().refusing_children.indices().collect::<Vec<_>>()),
                11=>{
                    let leaf=self.leaves.as_ref().and_then(|t|t.get(key));
                    write!(out,"{:?}",leaf.map(|s|s.map(|r|alloc::rc::Rc::as_ptr(r).cast::<()>())))
                }
                12=>write!(out,"{:?}",n.unwrap().text()),
                13=>write!(out,"{:?}",n.unwrap().paragraph_limit),
                14=>write!(out,"{:?}",n.unwrap().style),
                15=>write!(out,"{:?}",n.unwrap().text_style),
                16=>write!(out,"{:?}",self.free),
                _=>unreachable!()
            };
        }
