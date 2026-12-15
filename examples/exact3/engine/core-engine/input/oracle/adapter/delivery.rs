    fn ce_publish_action(&mut self, id:exact_core::SlotId, changed:Vec<exact_plan::SlotsId>, writes:&mut Vec<Write>) -> Verdict {
        let slots:Vec<_>=changed.iter().map(|slot|slot.0).collect();
        let route=self.plan.router;
        let mut cursor=[0u32;3];
        let mut opened=None;
        let mut messages=Vec::new();
        #[cfg(all(feature="development",not(exact_core_no_std),not(exact_core_product)))]
        let (start,mut pcs)=(writes.len(),Vec::with_capacity(changed.len()));
        loop {
            let at=cursor[0] as usize;
            let op=input_k::ce_input_delivery(false,&slots,route.is_some(),route.map_or(0,|r|r.0),
                cfg!(not(exact_core_no_std)),cfg!(all(feature="development",not(exact_core_no_std),not(exact_core_product))),
                &mut cursor).unwrap();
            match op {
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
                    self.apply_window_commit(cursor[2]!=0,reset,windows);
                }
                40=>self.window.surface_messages.append(&mut messages),
                code=>return Verdict::ALL[code as usize],
            }
        }
    }
