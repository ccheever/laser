        let mut fresh=Vec::with_capacity(3*built.fresh.len());
        built.fresh_runs(|(_,run,offset),range| {
            for (i,row) in built.fresh[range].iter().enumerate(){
                fresh.extend([row.item.node.node,run as u32,(offset+i) as u32]);
            }
        });
        let starts=built.splices.iter().map(|s|s.at as u32).collect::<Vec<_>>();
        let mut rows=Vec::with_capacity(5*(built.keyed.len()+last.keyed.nodes.len()));
        for (&node,key) in built.keyed.iter().map(|(n,k)|(n,*k))
            .chain(last.keyed.nodes.iter().map(|(n,k)|(n,Some(*k)))) {
            let pos=numbers.id(node).and_then(|id|last.rows.index(id));
            let (visit,outlet)=key.unwrap_or_default();
            rows.extend([u64::from(node),visit,outlet.into(),key.is_some() as u64,
                pos.map_or(u64::MAX,|i|i as u64)]);
        }
        let ids=built.entries.keys().copied().collect::<Vec<_>>();
        let mut answers=vec![0;2*ids.len()];
        let inspected=ce_bindings::ce_projection_bind_built(&starts,&built.held,&fresh,
            &ids,&rows,built.keyed.len() as u32,&mut answers).unwrap();
        if inspected==u64::MAX {return Err("a keyed node was never published".into());}
        for ((entry,_),pair) in built.entries.values_mut().zip(answers.chunks_exact(2)) {
            (entry.node,entry.outlet)=(pair[0],pair[1]);
        }
