        let Some(dev)=self.inspect.dev.as_ref() else { return Vec::new() };
        let Some(session)=self.session.as_ref() else { return Vec::new() };
        let core=session.core();
        let reader=session.reader();
        let mut stack=Vec::<u64>::new();
        let mut loan=Vec::<u64>::new();
        let push=|stack:&mut Vec<u64>,loan:&[u64],parent:u64|{
            let at=stack.len();
            stack.resize(at+2*loan.len(),0);
            assert!(k::ce_inspect_push(loan,parent,&mut stack[at..]).unwrap());
        };
        let pack=|id:exact_core::SlotId| (u64::from(id.generation)<<32)|u64::from(id.slot);
        loan.extend(self.view.sites.roots.iter().copied().map(pack));
        push(&mut stack,&loan,0);
        let mut out=Vec::new();
        while let Some(parent)=stack.pop() {
            let raw=stack.pop().unwrap();
            let id=exact_core::SlotId{slot:raw as u32,generation:(raw>>32) as u32};
            let Some(row)=reader.get(id) else { continue };
            let site=self.view.sites.site(core,id).map(|(_,s)|s.declaration);
            let pack_node=|n:Option<u32>| n.map_or(0,|x|u64::from(x)+1);
            let unpack=|n:u64|n.checked_sub(1).map(|v|v as u32);
            let mut reply=[0;3];
            let status=k::ce_scene(true,site.is_some(),site.unwrap_or_default(),exact_core_plan::lists::VIEW,
                pack_node(self.view.numbers.held(id)),pack_node(reader.number(id)),parent,ANCESTRY,&mut reply).unwrap();
            assert!(status<2);
            #[cfg(debug_assertions)]
            dev.visits.set(dev.visits.get()+reply[2] as usize);
            if status==1 && keep(site.unwrap().into()) {
                let mount=Mounted{
                    use_id:use_id_for(core,id),site:site.unwrap().into(),
                    keys:Some(row_keys_for(core,id)),node:unpack(reply[0]),
                    test_id:row.properties.owned(StringProperty::TestId).ok().flatten(),
                };
                out.push(read(mount,unpack(parent)));
            }
            let order=reader.child_order(id);
            loan.clear();
            loan.extend((0..order.len()).filter_map(|i|order.get(i)).map(pack));
            push(&mut stack,&loan,reply[1]);
        }
        let _=dev;
        out
