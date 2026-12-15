        let (loan,bytes,slots) = self.projection_loan(scene_session,scene_revision,scene_generation,sizes,check_primary_snapshot);
        let mut update = vec![0;8+2*sizes.len()];
        let send = if check_primary_snapshot {ce_bindings::ce_image_sizes} else {ce_bindings::ce_image_sizes_for_scene};
        let answer = send(&loan,&bytes,&mut update).unwrap();
        if answer != 0 {return Verdict::ALL[answer as usize];}
        let n=update[0] as usize;
        let changes=update[8..8+2*n].chunks_exact(2).map(|pair| {
            let i=pair[0] as usize;
            let size=&sizes[i];
            (slots[i].unwrap(),size.node,size.generation,(pair[1]!=0).then_some((size.width,size.height)))
        });
        let session=self.session.as_mut().unwrap();
        if session.set_intrinsic_sizes(changes.clone().map(|(slot,_,_,dim)|(slot,dim))).is_err(){
            return Verdict::AppRefused;
        }
        for (_,node,g,dim) in changes {
            match dim {
                Some(value)=>self.host.image_intrinsics.insert(node,(g,value)),
                None=>self.host.image_intrinsics.remove(&node),
            }
        }
        self.view.status.changed(false);
        let record=exact_scene::Observation {
            session:update[1],revision:update[2],generation:update[3] as u32,node:update[4] as u32,
            node_generation:update[5] as u32,kind:update[6] as u32,phase:update[7] as u32,
            ..Default::default()
        };
        self.record(Cause::Event(Event::Observed{record,value:Vec::new()}),Verdict::Accepted,Vec::new());
        Verdict::Accepted
