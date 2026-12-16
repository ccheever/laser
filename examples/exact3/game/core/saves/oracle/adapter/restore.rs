        use crate::ks as k;
        let column_ids=saved_ids(schema.saved.len(),schema.saved.iter().map(|&s|schema.columns[s].id));
        let mut bindings=Scratch::<u32,32>::new(world.capabilities.len());
        let bodies=hook_bodies(&world);
        let mut unknown=None;
        let mut loaded=None;
        let mut relation=Vec::new();
        let mut state=k::GcSavesRestore::default();
        let mut status:Result<(),LoadError>=Ok(());
        loop {
            state=k::gc_saves_restore(state.action,state.index,status.is_ok(),save_count(p.columns.len()),
                save_count(p.resources.len()),save_count(p.capabilities.len()),save_count(world.capabilities.len())).unwrap();
            let i=state.index as usize;
            if state.action==9 {return Ok(world)}
            if state.action==10 {return Err(status.unwrap_err())}
            status=(|| -> Result<(),LoadError> {
                match state.action {
                    1=>{
                        let allocator=&mut Reader::new(p.allocator);
                        loaded=Some(world.store.decode_allocator(allocator)?);
                        allocator.finish()?;
                    }
                    2=>{
                        let entry=&p.columns[i];
                        let rows=&p.column_rows[i];
                        let pos=k::gc_saves_slot(&column_ids,entry.id).unwrap();
                        let slot=*schema.saved.get(pos as usize).ok_or(LoadError::UnknownComponent{id:entry.id})?;
                        let mut wire=Wire::default();
                        let current=world.store.columns()[slot].kind().shape().expect("a saved column");
                        saved_wire(entry.shape(),&current,entry.id,&mut wire)?;
                        let staged=if wire.is_empty() {
                            column_bytes(&current,entry.id,schema.registration.page_rows,rows)
                        } else {Cow::Borrowed(&rows[..])};
                        let r=&mut Reader::evolving(&staged,&wire);
                        world.store.decode_column(loaded.as_mut().unwrap(),slot,r)?;
                        r.finish()?;
                        if entry.id==<crate::hier::Links as Component>::ID {
                            relation=crate::hier::relation(&world,&mut Reader::evolving(rows,&wire))?;
                        }
                    }
                    3=>{world.store.restore(&loaded.take().unwrap());}
                    4=>crate::hier::check(&world,&relation).map_err(|(entity,rule)|LoadError::Links{entity,rule})?,
                    5=>{
                        let entry=&p.resources[i];
                        let slot=resource_slots[i] as usize;
                        let resource=schema.resources.get(slot).ok_or(LoadError::UnknownResource{id:entry.id})?;
                        if entry.digest.is_some() {return Ok(())}
                        if schema.content.contains(&slot) {return Err(LoadError::UnknownStorage{id:entry.id,storage:PACKED})}
                        let mut wire=Wire::default();
                        let ty=(resource.shape)();
                        saved_wire(entry.shape(),&ty,entry.id,&mut wire)?;
                        let raw=&p.resource_values[i];
                        let body=if wire.is_empty() && raw.first()==Some(&1) {resource_body(resource,&ty)} else {0};
                        let sequence=byte_sequence(&ty);
                        let stage=wire.is_empty() && (sequence || saved_width(&ty).is_some());
                        let mut dst=Scratch::<u8,64>::new(if stage || body!=0 {raw.len()} else {0});
                        let code=if body!=0 {6} else if stage {k::gc_saves_unpack(entry.id,sequence,raw,&mut dst).unwrap()} else {5};
                        let mut buffer=[0;65];
                        let input=if code==6 {
                            read_resource_bytes(body,entry.id,raw,&mut dst)?
                        } else if code==1 && !sequence && dst.len()<=65 {
                            buffer[0]=1;
                            let mut value=[0;64];
                            buffer[1..dst.len()].copy_from_slice(typed_bytes(&ty,&dst[1..],&mut value));
                            &buffer[..dst.len()]
                        } else if code==5 {&raw[..]} else {&dst[..]};
                        let r=&mut Reader::evolving(input,&wire);
                        let present=match code {
                            0|1|6=>{r.take(1)?;code!=0},
                            2=>return Err(DecodeError::End{at:0}.into()),
                            3=>return Err(DecodeError::Invalid{at:0,what:"a bool"}.into()),
                            4=>return Err(DecodeError::Invalid{at:1,what:"the end of the value"}.into()),
                            5=>r.bool()?,
                            _=>unreachable!(),
                        };
                        let value=present.then(||(resource.decode)(r)).transpose()?;
                        r.finish()?;
                        if let Some(value)=value {
                            let revision=world.store.mark();
                            world.resources.set(slot,value,revision);
                        }
                    }
                    6=>{
                        let outbox=world.outbox.get_mut();
                        outbox.messages=crate::data::decode::<Vec<Message>>(p.messages)?;
                        outbox.cues=crate::data::decode::<Vec<Cue>>(p.cues)?;
                        outbox.digest=p.digest;
                    }
                    7=>{
                        if i==0 {
                            let (keys,saved)=name_loan(p.capabilities.iter().map(|c|c.0));
                            let (labels,hooks)=name_loan(world.capabilities.iter().map(|c|c.name()));
                            let first=k::gc_saves_bind(&saved,&keys,&hooks,&labels,&mut bindings).unwrap();
                            assert!(first as usize<=saved.len());
                            unknown=Some(first as usize);
                        }
                        if unknown==Some(i) {
                            return Err(LoadError::UnknownCapability{name:p.capabilities[i].0.into()})
                        }
                    }
                    8=>{
                        let capability=&mut world.capabilities[i];
                        let named=p.capabilities.get(bindings[i] as usize);
                        let raw=named.map_or(&[][..],|c|c.1);
                        let word;
                        let mut payload=raw;
                        if let Some(ids)=&bodies {
                            let loaded=k::gc_saves_loaded(ids,i as u32,raw).unwrap();
                            if loaded.status==0 {
                                word=claim_word(schema,i,ids[i],capability.name(),loaded.word).to_le_bytes();
                                payload=&word[..loaded.at as usize];
                            }
                        }
                        // A mismatched codec still owns its typed rejection.
                        let mut r=Reader::new(payload);
                        capability.load(&mut r)?;
                        r.finish()?;
                    }
                    _=>unreachable!(),
                }
                Ok(())
            })();
        }
