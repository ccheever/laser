        let before=self.view.epoch.active(self.view.generation);
        let (loan,bytes,slots) = self.projection_loan(scene_session,scene_revision,scene_generation,sizes,check_primary_snapshot);
        let mut update = vec![0;8+2*sizes.len()];
        let mut ranges=Vec::new();
        if let Some(last)=&self.view.last {
            for slot in slots.iter().flatten() {
                if let Some(index)=last.rows.index(*slot) {
                    ranges.extend([self.view.epoch.span(before,index as u32),
                        last.tables.items[index].children.len() as u64]);
                }
            }
        }
        let after=self.view.epoch.active(self.view.generation);
        let answer=ce_bindings::ce_projection_media_batch(self.view.last.is_some(),
            before,after,&ranges,&loan,&bytes,&mut update).unwrap();
        if answer != 0 {return Verdict::ALL[answer as usize];}
        let n=update[0] as usize;
        let changes=update[8..8+2*n].chunks_exact(2).map(|pair| {
            let i=pair[0] as usize;
            let size=&sizes[i];
            (slots[i].unwrap(),(pair[1]!=0).then_some((size.width,size.height)))
        });
        let session=self.session.as_mut().unwrap();
        if session.set_intrinsic_sizes(changes).is_err(){
            return Verdict::AppRefused;
        }
        assert!(self.host.image_intrinsics.0.get_mut().commit(0,&loan,&update).unwrap());
        self.view.status.changed(false);
        let record=exact_scene::Observation {
            session:update[1],revision:update[2],generation:update[3] as u32,node:update[4] as u32,
            node_generation:update[5] as u32,kind:update[6] as u32,phase:update[7] as u32,
            ..Default::default()
        };
        self.record(Cause::Event(Event::Observed{record,value:Vec::new()}),Verdict::Accepted,Vec::new());
        Verdict::Accepted
