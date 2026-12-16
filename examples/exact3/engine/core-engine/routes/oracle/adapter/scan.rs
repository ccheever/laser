        let mut current=Some(node);
        let mut cursor=[0;2];
        while let Some(node)=current {
            let held=last.keyed.nodes.get(&node).and_then(|(visit,_)|entry(*visit));
            let mut over=held.and_then(|h|selected.over(h.order));
            let row=held.unwrap_or_default();
            let mut request=k::ce_routes_scan(false,held.is_some(),over.is_some(),node,row.node,row.outlet,&mut cursor).unwrap();
            loop {
                match request {
                    1=>return true,
                    2=>{current=scene.parent(node);break},
                    3=>{
                        let next=over.as_mut().unwrap().next();
                        let row=next.and_then(entry).unwrap_or_default();
                        request=k::ce_routes_scan(true,next.is_some(),true,node,row.node,row.outlet,&mut cursor).unwrap();
                    }
                    _=>unreachable!()
                }
            }
        }
        false
