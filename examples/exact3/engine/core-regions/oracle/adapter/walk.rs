        let mut inline=[0u32;34];
        let mut spill=Vec::new();
        let mut parents: Vec<Node<Value>>=Vec::new();
        let root=GROUP;
        let initial=INSIDE;
        let mut count=crate::count32(FOREST.tree.children(root).len())?;
        let mut child=0;
        let mut event=0;
        'walk: loop {
            let words=if spill.is_empty(){&mut inline[..]}else{&mut spill[..]};
            let op=regions_k::ffi::cr_walk(words,event,child,count,initial).unwrap();
            match op{
                0=>{break;}
                1=>{}
                2=>{
                    let node=parents.pop().unwrap();
                    match parents.last_mut(){
                        Some(parent)=>parent.children.push(node),
                        None=>rows.push(node)
                    }
                    event=4;
                    continue
                }
                3=>{
                    if spill.is_empty(){spill.extend_from_slice(&inline);}
                    let capacity=spill.len().saturating_mul(2).min(u32::MAX as usize);
                    if capacity==spill.len(){return Err(Trap::ValueTooLarge{pc:0})}
                    spill.resize(capacity,0);
                    continue
                }
                _=>unreachable!()
            }
            let level=words[0] as usize;
            let offset=2+4*level;
            let at=if level==0{root}else{Group::Node(words[offset])};
            let position=words[offset+1];
            let site=&FOREST.tree.children(at)[position as usize].1;
            let prefix=parents.last().map_or(prefix,|node|node.row.key.as_str());
            let path=PATH(prefix,position);
            event=1;
            let rows=match parents.last_mut(){
                Some(parent)=>&mut parent.children,
                None=>&mut *rows,
            };
