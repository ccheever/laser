        let mut queries=Vec::new();
        let mut pictures=Vec::new();
        for cmd in &pending {
            match cmd {
                PendingHostCommand::Focus(id)|PendingHostCommand::ScrollBy(id,_)|
                PendingHostCommand::Reveal(RevealTarget::Element(id),_)=>{
                    queries.push(id);
                    pictures.push(0);
                }
                PendingHostCommand::Share(Some(request))=>{
                    for id in &request.pictures {queries.push(id);pictures.push(1);}
                }
                _=>{}
            }
        }
        let mut slots=Vec::new();
        let mut resolved=vec![0;queries.len()];
        if !queries.is_empty() {
            let mut ids=Vec::new();
            let mut roots=Vec::new();
            let mut children=Vec::new();
            let mut stops=Vec::new();
            let mut names=Vec::new();
            let mut ends=Vec::new();
            let mut live=Vec::new();
            let key=|id:exact_core::SlotId|(u64::from(id.generation)<<32)|u64::from(id.slot);
            if let Some(session)=self.session.as_ref(){
                let reader=session.reader();
                roots.extend(self.view.sites.roots.iter().copied().map(key));
                for row in (0..reader.len()).filter_map(|i|reader.node_at(i)){
                    let slot=row.id;
                    let name=row.properties.owned(exact_core::scene_delta::StringProperty::Id).ok().flatten();
                    let node=self.view.numbers.held(slot).or_else(||reader.number(slot));
                    slots.push((node.unwrap_or_default(),slot));
                    ids.push(key(slot));
                    live.push(u8::from(name.is_some() && node.is_some()));
                    names.extend_from_slice(name.as_deref().unwrap_or_default().as_bytes());
                    ends.push(u32::try_from(names.len()).unwrap());
                    let order=reader.child_order(slot);
                    children.extend((0..order.len()).filter_map(|i|order.get(i)).map(key));
                    stops.push(u32::try_from(children.len()).unwrap());
                }
            }
            for query in queries {
                names.extend_from_slice(query.as_bytes());
                ends.push(u32::try_from(names.len()).unwrap());
            }
            assert!(input_k::ce_input_host_project(&ids,&roots,&children,&stops,&live,&names,&ends,
                &pictures,&mut resolved).unwrap());
        }
        let mut rest=resolved.as_slice();
        let mut take=|n|{
            let (batch,tail)=rest.split_at(n);
            rest=tail;
            batch
        };
        let lookup=|index:u32|slots.get(index.checked_sub(1)? as usize);
