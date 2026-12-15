    // Handles are positions in the borrow of self.frames. K chooses the
    // visible binding and returns its owning frame.
    fn request(&self, query:u32, key:u32, root:bool) -> Option<usize> {
        let mut links = Vec::new();
        let mut payloads = Vec::new();
        let mut bindings = Vec::new();
        for (i, f) in self.frames.iter().enumerate() {
            let handle = i as u32 + 1;
            let (tag, region, payload) = match f.as_ref() {
                DevFrame::When{region,arm,..} => (0,*region,*arm as u32),
                DevFrame::Row{region,index,..} => (1,*region,*index as u32),
                DevFrame::Bound{region,arm,..} => (2,*region,*arm as u32),
                DevFrame::ComponentUse{carrier_region,args,values,..} => {
                    for &k in args.keys() { bindings.extend([handle,5,k,handle]); }
                    for &k in values.keys() { bindings.extend([handle,6,k,handle]); }
                    (3,*carrier_region,0)
                }
            };
            for &k in f.slots().keys() { bindings.extend([handle,4,k,handle]); }
            links.extend([tag, i as u32, region, payload, 0, 0, 0]);
            payloads.push(handle);
        }
        let result = snapshot_abi::snapshot::ce_snapshot_scope_read(
            &links,&payloads,&bindings,self.frames.len() as u32,query,key,root).unwrap();
        usize::try_from(result).ok()
    }

    fn source_frame(&self, query:u32, key:u32) -> Option<&DevFrame> {
        let index = self.request(query,key,false)?;
        Some(self.frames[index-1].as_ref())
    }

    fn component_arg(&self, derive_id: u32) -> Option<&exact_plan::Code> {
        let DevFrame::ComponentUse{args,..} = self.source_frame(5,derive_id)? else {unreachable!()};
        args.get(&derive_id)
    }

    fn component_arg_val(&self, derive_id: u32) -> Option<&Value> {
        let DevFrame::ComponentUse{values,..} = self.source_frame(6,derive_id)? else {unreachable!()};
        values.get(&derive_id)
    }

    fn frame_slot_val(&self, id:u32) -> Option<&Value> {
        self.source_frame(4,id)?.slots().get(&id)
    }
}
