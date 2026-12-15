        use crate::ks as k;
        let column_ids=saved_ids(schema.saved.len(),schema.saved.iter().map(|&s|schema.columns[s].id));
        let resource_ids=saved_ids(schema.resources.len(),schema.resources.iter().map(|r|r.id));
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
                        entry.shape().evolved(&current,entry.id,&mut wire)?;
                        let r=&mut Reader::evolving(rows,&wire);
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
                        let slot=k::gc_saves_slot(&resource_ids,entry.id).unwrap() as usize;
                        let resource=schema.resources.get(slot).ok_or(LoadError::UnknownResource{id:entry.id})?;
                        if entry.digest.is_some() {return Ok(())}
                        if schema.content.contains(&slot) {return Err(LoadError::UnknownStorage{id:entry.id,storage:PACKED})}
                        let mut wire=Wire::default();
                        entry.shape().evolved(&(resource.shape)(),entry.id,&mut wire)?;
                        let r=&mut Reader::evolving(&p.resource_values[i],&wire);
                        if r.bool()? {
                            let value=(resource.decode)(r)?;
                            let revision=world.store.mark();
                            world.resources.set(slot,value,revision);
                        }
                        r.finish()?;
                    }
                    6=>{
                        let outbox=world.outbox.get_mut();
                        outbox.messages=crate::data::decode::<Vec<Message>>(p.messages)?;
                        outbox.cues=crate::data::decode::<Vec<Cue>>(p.cues)?;
                        outbox.digest=p.digest;
                    }
                    7=>{
                        let name=p.capabilities[i].0;
                        if !world.capabilities.iter().any(|c|k::gc_saves_name(name.as_bytes(),c.name().as_bytes()).unwrap()) {
                            return Err(LoadError::UnknownCapability{name:name.into()})
                        }
                    }
                    8=>{
                        let capability=&mut world.capabilities[i];
                        let named=p.capabilities.iter().find(|c|k::gc_saves_name(c.0.as_bytes(),capability.name().as_bytes()).unwrap());
                        let mut r=Reader::new(named.map_or(&[],|c|c.1));
                        capability.load(&mut r)?;
                        r.finish()?;
                    }
                    _=>unreachable!(),
                }
                Ok(())
            })();
        }
