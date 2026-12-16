        let sizes=&mut self.host.image_intrinsics;
        if sizes.is_empty(){return}
        if revision.header.whole!=0 {
            let snapshot=self.view.scene.snapshot();
            let n=sizes.0.get_mut().length(0).unwrap();
            let shown=(0..n).map(|i|{
                let [key,_]=sizes.exchange(3,i,0,0).unwrap();
                snapshot.item(key as u32).map_or(u64::MAX,|row|row.node.generation.into())
            }).collect::<Vec<_>>();
            assert!(sizes.0.get_mut().snapshot(0,&shown).unwrap());
        } else {
            let removed=revision.removals.iter().flat_map(|r|[r.table as u64,r.key]).collect::<Vec<_>>();
            let changed=revision.nodes.iter().map(|r|u64::from(r.node)|(u64::from(r.generation)<<32)).collect::<Vec<_>>();
            assert!(sizes.0.get_mut().retire(0,exact_scene::Table::Node as u32,&removed,&changed).unwrap());
        }
