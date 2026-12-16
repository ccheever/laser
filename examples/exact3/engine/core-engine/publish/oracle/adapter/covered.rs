            let key=|id:&exact_core::SlotId|(u64::from(id.generation)<<32)|u64::from(id.slot);
            let slot=|x:u64|exact_core::SlotId{slot:x as u32,generation:(x>>32) as u32};
            let previous:Vec<_>=self.view.covered_headers.iter().map(key).collect();
            let resolved:Vec<_>=projection.tables.sides.covered.keys()
                .filter_map(|&node|numbers.resolve(&reader,node as u32)).map(|id|key(&id)).collect();
            let mut ordered=vec![0;resolved.len()];
            let mut gone=vec![0;previous.len()];
            let mut added=vec![0;resolved.len()];
            let mut counts=[0;3];
            assert!(k::ce_publish_headers(&previous,&resolved,&mut ordered,&mut gone,&mut added,&mut counts).unwrap());
            if counts[0]!=0 || counts[1]!=0 {
                let leaving:Vec<_>=gone[..counts[0] as usize].iter().map(|&i|slot(previous[i as usize])).collect();
                let entering:Vec<_>=added[..counts[1] as usize].iter().map(|&i|slot(ordered[i as usize])).collect();
                let next_covered=ordered[..counts[2] as usize].iter().copied().map(slot).collect();
