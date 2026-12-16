    pub(super) fn ce_publish_action(&mut self, reorder:bool, id:exact_core::SlotId, changed:Vec<exact_plan::SlotsId>, writes:&mut Vec<Write>) -> Verdict {
        let slots:Vec<_>=changed.iter().map(|slot|slot.0).collect();
        let route=self.plan.router;

        let mut opened=None;
        let mut messages=Vec::new();
        #[cfg(all(feature="development",not(exact_core_no_std),not(exact_core_product)))]
        let (start,mut pcs)=(writes.len(),Vec::with_capacity(changed.len()));
        let mut effects=vec![0u64;slots.len()*2+7];
        let count=input_k::ce_input_delivery_batch(&slots,route.is_some(),route.map_or(0,|r|r.0),
            cfg!(not(exact_core_no_std)),cfg!(all(feature="development",not(exact_core_no_std),not(exact_core_product))),
            reorder,&mut effects).unwrap();
        for effect in &effects[..count as usize] {
            let at=(effect>>32) as usize;
            match *effect as u32 {
                32=>{
                    let slot=changed[at];
                    let session=self.session.as_ref().unwrap();
                    #[cfg(all(feature="development",not(exact_core_no_std),not(exact_core_product)))]
                    pcs.push(session.last_write_pc(slot));
                    writes.push(journal::write(&self.plan,slot,session.slot(slot).unwrap()));
                }
                33=>{
                    routing::reproject::<DATA,ROUTES,SELECT>(&self.plan,self.session.as_mut().unwrap(),
                        self.window.split_geometry(),&mut self.url,&mut self.view.entries,&self.view.covered);
                    self.view.status.changed(true);
                }
                34=>opened=Some(Self::collect_window_commit(self.session.as_mut().unwrap(),self.window.webpage_origin.as_deref())),
                35=>messages=Self::collect_surface_messages(self.session.as_mut().unwrap()),
                36=>{self.view.status.changed(false);}
                #[cfg(not(exact_core_no_std))]
                37=>self.collect_host_commands(Some(id)),
                #[cfg(all(feature="development",not(exact_core_no_std),not(exact_core_product)))]
                38=>self.attach_write_sources(&mut writes[start..],&pcs),
                39=>{
                    let (reset,windows)=opened.take().unwrap();
                    self.apply_window_commit(at!=0,reset,windows);
                }
                40=>self.window.surface_messages.extend(core::mem::take(&mut messages)),
                _=>unreachable!(),
            }
        }
        Verdict::Accepted
    }

    pub(super) fn ce_named(reorder:bool,name:&str)->String{
        let mut bytes=vec![0;name.len()+13];
        let n=input_k::ce_input_named(reorder,name.as_bytes(),&mut bytes).unwrap();
        bytes.truncate(n as usize);
        String::from_utf8(bytes).unwrap()
    }
