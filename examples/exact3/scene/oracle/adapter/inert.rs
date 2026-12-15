        // Lend a dense projection of the retained node and entry maps.
        let mut nodes=vec![0;8+self.items.len()*8];
        nodes[5]=self.items.len() as u32;
        for (row,item) in nodes[8..].chunks_exact_mut(8).zip(self.items.values()) {
            let n=item.node;
            let parent=self.parents.get(&n.node);
            row[0]=n.node;
            row[1]=n.generation;
            row[2]=n.flags;
            row[3]=parent.copied().unwrap_or_default();
            row[5]=parent.is_some() as u32;
        }
        let mut entries=Vec::new();
        for (e,_) in self.sides.entries.values() {
            entries.extend([e.visit,e.node as u64 | (e.outlet as u64)<<32,
                e.order as u64 | (e.column as u64)<<32,
                e.modal_group as u64 | (e.presentation as u64)<<32,e.presented_stack as u64]);
        }
        let count=entries.len()/5;
        let mut order=vec![0;count];
        let mut parts=vec![0;count];
        let mut effects=vec![0;count];
        assert!(scene_k::ffi::scene_snapshot_covered_entry_roots(
            &entries,true,&mut order,&mut parts,&mut effects).unwrap());
        for (row,_) in self.sides.covered.values() {
            entries.extend([0,row.node as u64,0,0,0]);
            effects.push((row.whole!=0) as u32);
        }
        match scene_k::ffi::scene_inert(&nodes,&entries,&effects,node).unwrap() {
            0=>false, 1=>true, error=>panic!("invalid retained entry packet {error}")
        }
