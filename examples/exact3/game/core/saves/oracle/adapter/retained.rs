        use crate::ks as k;
        self.whole();
        let at=Location::caller();
        let (world,schema)=(&self.world,&self.world.schema);
        let mut shapes=Writer::new();
        let mut values=Writer::new();
        let mut entries=Vec::new();
        let omit:Vec<_>=omit_paged.iter().filter(|_|OMIT).map(|p|p.0).collect();
        let content_bytes=world.resources.bytes_in_save();
        for &slot in &schema.saved {
            let col=&world.store.columns()[slot];
            entries.extend([col.kind().id(),0,0]);
            shapes.section(|w|col.kind().shape().unwrap().encode(w));
            values.section(|w|col.encode(w,at));
        }
        for &slot in &schema.resources_by_id {
            let res=schema.resources[slot];
            let content=schema.content.contains(&slot);
            let digest=if content && !content_bytes {
                (schema.registration.content_ops().digest)(&world.resources,slot)
            } else {
                let ty=(res.shape)();
                shapes.section(|w|ty.encode(w));
                if !omit.contains(&res.id) {
                    values.section(|w|saved_value(world,slot,res.id,&ty,w));
                }
                0
            };
            entries.extend([res.id,u64::from(content),digest]);
        }
        let mut shape=Writer::new();
        let ty=(self.calls.args_shape)();
        ty.encode(&mut shape);
        let mut args=Writer::new();
        (self.calls.encode_args)(&*self.args,&mut args);
        let mut sealed=Writer::new();
        if !schema.content.is_empty() {
            (self.calls.encode_args)(&*self.content_args,&mut sealed);
        }
        let mut words=[0;16];
        let (current,setup)=saved_words(&ty,args.as_bytes(),sealed.as_bytes(),&mut words);
        let mut allocator=Writer::new();
        world.store.encode_allocator(&mut allocator,at);
        let mut input=Writer::new();
        self.pending().write(&self.input.moves,&self.input.anchors,&mut input);
        let outbox=world.outbox.borrow();
        let messages=crate::data::encode(&outbox.messages);
        let cues=crate::data::encode(&outbox.cues);
        let caps=self.save_caps();
        let mut tags=vec![0;entries.len()/3];
        let mut dst=vec![0;values.as_bytes().len()+shapes.as_bytes().len()+256];
        loop {
            let result=k::gc_saves_write(self.identity.logic,self.identity.content,
                schema.registration.hz,world.tick,world.seed,shape.as_bytes(),current,setup,allocator.as_bytes(),save_count(schema.saved.len()),&entries,
                shapes.as_bytes(),values.as_bytes(),&omit,COMPRESS,content_bytes,false,input.as_bytes(),
                &messages,&cues,outbox.digest,&caps,&mut tags,&mut dst).unwrap();
            if result.status==3 {
                dst.resize(dst.len()*2,0);
                continue;
            }
            assert_eq!(result.status,0);
            dst.truncate(result.length as usize);
            return dst;
        }
