        let sizes=&mut self.host.image_intrinsics;
        if sizes.is_empty(){return}
        if revision.header.whole!=0 {
            let snapshot=self.view.scene.snapshot();
            let mut i=0;
            while let Some([key,_])=sizes.exchange(3,i,0,0) {
                let id=key as u32;
                let shown=snapshot.item(id).map_or(u64::MAX,|item|item.node.generation.into());
                if ce_bindings::ce_retire_image_sizes(true,false,key>>32,shown).unwrap() {
                    sizes.remove(&id);
                } else {i+=1;}
            }
            return
        }
        for gone in &revision.removals {
            if ce_bindings::ce_retire_image_sizes(false,gone.table==exact_scene::Table::Node as u32,0,u64::MAX).unwrap(){
                sizes.remove(&(gone.key as u32));
            }
        }
        for row in &revision.nodes {
            if let Some((old_gen,_))=sizes.get(&row.node) {
                if ce_bindings::ce_retire_image_sizes(false,false,old_gen.into(),row.generation.into()).unwrap(){
                    sizes.remove(&row.node);
                }
            }
        }
