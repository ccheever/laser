                    // Each use supplies one lexical binding for its definition.
                    // An inner use with no slot must shadow the caller too.
                    let mut links=Vec::with_capacity(slot_links.len()*7);
                    let mut defs=Vec::with_capacity(slot_links.len()*4);
                    for (i,link) in slot_links.iter().enumerate() {
                        let handle=i as u32+1;
                        links.extend([3,i as u32,0,0,link.def.0,0,0]);
                        defs.extend([handle,5,link.def.0,i as u32]);
                    }
                    let selected=snapshot_abi::snapshot::ce_snapshot_scope_read(
                        &links,&[],&defs,slot_links.len() as u32,5,sl.def.0,false).unwrap();
                    assert!(selected>= -1);
                    if let Ok(pos)=usize::try_from(selected) {
