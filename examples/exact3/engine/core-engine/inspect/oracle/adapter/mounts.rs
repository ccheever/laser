    fn inspect_mounts(&self,mode:u32,sites:&[u64])->Vec<SelectionMount>{
        let Some(dev)=self.inspect.dev.as_ref() else {return Vec::new()};
        if self.shell.session==0 {return Vec::new()}
        let session=self.session.as_ref().unwrap();
        let core=session.core();
        let reader=session.reader();
        let pack=|id:exact_core::SlotId| (u64::from(id.generation)<<32)|u64::from(id.slot);
        let number=|n:Option<u32>| n.map_or(0,|x|u64::from(x)+1);
        let unpack=|n:u64|n.checked_sub(1).map(|v|v as u32);
        let mut walk=k::CeInspectWalk::default();
        #[cfg(debug_assertions)]
        {walk.visits=dev.visits.get() as u64;}
        let mut stack=Vec::new();
        let mut children:Vec<_>=self.view.sites.roots.iter().copied().map(pack).collect();
        let mut out=Vec::new();
        while walk.phase!=2 {
            let id=exact_core::SlotId{slot:walk.key as u32,generation:(walk.key>>32) as u32};
            let row=(walk.phase==1).then(||reader.get(id)).flatten();
            let mut loan=k::CeInspectNode{key:walk.key,..Default::default()};
            if row.is_some() {
                let site=self.view.sites.site(core,id).map(|(_,s)|s.declaration);
                loan.readable=1;
                loan.site=site.is_some() as u32;
                loan.declaration=site.unwrap_or_default();
                loan.held=number(self.view.numbers.held(id));
                loan.number=number(reader.number(id));
                let order=reader.child_order(id);
                children.extend((0..order.len()).filter_map(|i|order.get(i)).map(pack));
            }
            let reply=loop {
                let step=k::ce_inspect_step(&mut walk,&mut stack,mode,exact_core_plan::lists::VIEW,sites,&children,&loan).unwrap();
                match step.status {
                    0=>break step,
                    1=>stack.resize((stack.len()*2).max(2*children.len()).max(8),0),
                    _=>unreachable!(),
                }
            };
            children.clear();
            if reply.emit!=0 {
                out.push((Mounted{
                    use_id:use_id_for(core,id),site:loan.declaration.into(),
                    keys:Some(row_keys_for(core,id)),node:unpack(reply.node),
                    test_id:row.unwrap().properties.owned(StringProperty::TestId).ok().flatten(),
                },unpack(reply.parent)));
            }
        }
        #[cfg(debug_assertions)]
        dev.visits.set(walk.visits as usize);
        let _=dev;
        out
    }
