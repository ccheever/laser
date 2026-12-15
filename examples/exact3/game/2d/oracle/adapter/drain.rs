        let mut slots=self.scopes.borrow_mut();
        let (s,i)=crate::sync::seek(&slots,&out.view(),0);
        #[cfg(debug_assertions)]
        let scan=self.scan.get();
        #[cfg(not(debug_assertions))]
        let scan=false;
        let plan=crate::g2::g2_drain(false,self.shelf.ready(),s==3,scan).unwrap();
        if plan&1==0 {return;}
        let pending=slots.remove(i).1;
        drop(slots);
        #[cfg(debug_assertions)]
        if plan&2!=0 {
            out.inspect_picture_records(|record| {
                self.visits.set(crate::g2::g2_picture_visit(self.visits.get()).unwrap());
                std::hint::black_box(record);
            });
        }
        if plan&4!=0 {
            for (id,mut payload) in pending {
                #[cfg(debug_assertions)]
                self.visits.set(crate::g2::g2_picture_visit(self.visits.get()).unwrap());
                let pair=crate::g2::g2_pivot(&payload.bytes).unwrap();
                let mut pivot=Vec2::new(f32::from_bits(pair as u32),f32::from_bits((pair>>32) as u32));
                let placement=pictures.place(payload.region,payload.flip,&mut pivot).map(|(uv,sample,_)|{
                    let [u,v,r,b]=uv.map(f32::to_bits);
                    [pivot.x.to_bits(),pivot.y.to_bits(),u,v,r,b,u32::from_le_bytes(sample)]
                });
                    if crate::g2::g2_arrived(&mut payload.bytes,placement.as_ref().map_or(&[][..],|p|p.as_slice())).unwrap(){
                    out.update_payload(id,&payload.bytes);
                }
            }
        }
        if plan&8!=0 {out.cancel_wait(&self.scopes);}
    }
    fn clear(&self,scope:Scope){
        let mut slots=self.scopes.borrow_mut();
        let (s,i)=crate::sync::seek(&slots,&scope,0);
        if crate::g2::g2_drain(true,false,s==3,false).unwrap()&1!=0 {slots.remove(i);}
    }
