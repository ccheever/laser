        fn field(out:&mut String,tag:u32,first:bool,v:Option<(u64,u32)>) {
            let mut buf=[0u8;80];
            let (value,generation)=v.unwrap_or_default();
            let n=tree_k::la_tree_state_value(&mut buf,tag,first,v.is_some(),value,generation).unwrap();
            assert!(n>0);
            out.push_str(core::str::from_utf8(&buf[..n as usize]).unwrap());
        }
        fn list(out:&mut String,tag:u32,items:impl Iterator<Item=(u64,u32)>) {
            let mut first=true;
            for v in items {
                field(out,tag,first,Some(v));
                first=false;
            }
            field(out,tag,first,None);
        }
        fn nested(out:&mut String,tag:u32,values:&[u64],name:&str) {
            let mut buf=[0;320];
            let n=tree_k::la_tree_state_nested(&mut buf,tag,values,name.as_bytes()).unwrap();
            assert!(n>0);
            out.push_str(core::str::from_utf8(&buf[..n as usize]).unwrap());
        }
        fn string(out:&mut String,mut s:&str) {
            let mut buf=[0;3074];
            let mut first=true;
            loop {
                let end=s.floor_char_boundary(512);
                let last=end==s.len();
                let n=tree_k::la_tree_state_string(&mut buf,&s.as_bytes()[..end],first,last).unwrap();
                assert!(n>0);
                out.push_str(core::str::from_utf8(&buf[..n as usize]).unwrap());
                if last {break}
                s=&s[end..];
                first=false;
            }
        }
        let pair=|k:NodeKey|(u64::from(k.index),k.generation);
        let mut cursor=[0u32;2];
        let mut bytes=[0u8;80];
        loop {
            let index=cursor[0];
            let slot=self.slots.get(index as usize);
            let generation=slot.map_or(0,|p|p.0);
            let n=slot.and_then(|p|p.1.as_deref());
            let action=tree_k::la_tree_state_step(&mut cursor,&mut bytes,tree_count(self.slots.len()),
                generation,n.is_some(),n.map_or(0,|v|v.unsupported_boxes),
                n.map_or(0,|v|tree_count(v.refusing_children.count()))).unwrap();
            out.push_str(core::str::from_utf8(&bytes[..(action>>8) as usize]).unwrap());
            let key=NodeKey{index,generation};
            let tag=action&255;
            match tag {
                0=>return,
                1=>continue,
                2=>field(out,tag,true,n.unwrap().parent.map(pair)),
                3=>field(out,tag,true,self.child_index(key).map(|i|(i as u64,0))),
                4=>list(out,tag,n.unwrap().children.iter().copied().map(pair)),
                5=>field(out,tag,true,Some((n.unwrap().epoch.0,0))),
                6=>field(out,tag,true,Some((n.unwrap().style_epoch.0,0))),
                7=>{
                    let d=&n.unwrap().deps;
                    nested(out,7,&[d.percentage[0],d.percentage[1],d.calc[0],d.calc[1],
                        d.available_block,d.viewport,d.clearance,d.nan_lengths],"")
                }
                8=>{
                    let v=&n.unwrap().keyword_children;
                    nested(out,8,&[v.items.into(),v.unread.into()],"")
                }
                9=>match n.unwrap().refusal.as_deref() {
                    None=>nested(out,9,&[0],""),
                    Some(LayoutRefusal::UnsupportedWritingMode)=>nested(out,9,&[1],""),
                    Some(LayoutRefusal::UnlinkedSolver(name))=>nested(out,9,&[2],name),
                    _=>unreachable!()
                },
                10=>list(out,tag,n.unwrap().refusing_children.indices().map(|i|(i as u64,0))),
                11=>{
                    let leaf=self.leaves.as_ref().and_then(|t|t.get(key));
                    let address=leaf.map(|s|(s.map_or(0,|r|alloc::rc::Rc::as_ptr(r).addr() as u64),0));
                    field(out,tag,true,address)
                }
                12=>string(out,n.unwrap().text()),
                13=>field(out,tag,true,n.unwrap().paragraph_limit.map(|v|(u64::from(v.get()),0))),
                14=>write!(out,"{:?}",n.unwrap().style).unwrap(),
                15=>write!(out,"{:?}",n.unwrap().text_style).unwrap(),
                16=>list(out,tag,self.free_keys().iter().map(|&i|(u64::from(i),0))),
                _=>unreachable!()
            }
        }
