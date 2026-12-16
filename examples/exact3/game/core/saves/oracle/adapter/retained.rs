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
            let ty=col.kind().shape().unwrap();
            shapes.section(|w|ty.encode(w));
            let mut raw=Writer::new();
            col.encode(&mut raw,at);
            section_emit(&mut values,&column_bytes(&ty,col.kind().id(),schema.registration.page_rows,raw.as_bytes()));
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
        let mut registered=[0;32];
        let n=registered_bytes(&ty,schema,&mut registered);
        if n==0 {ty.encode(&mut shape)} else {shape.raw(&registered[..n]);}
        let mut args=Writer::new();
        encode_saved(self.calls,&*self.args,&mut args);
        let mut sealed=Writer::new();
        if !schema.content.is_empty() {
            encode_saved(self.calls,&*self.content_args,&mut sealed);
        }
        let mut words=[0;16];
        let (current,setup)=saved_words(&ty,args.as_bytes(),sealed.as_bytes(),&mut words);
        let mut allocator=Writer::new();
        world.store.encode_allocator(&mut allocator,at);
        let mut input=Writer::new();
        self.pending().encode(&mut input);
        self.input.moves.encode(&mut input);
        let mut anchors=Writer::new();
        self.input.anchors.primary.encode(&mut anchors);
        #[cfg(exact_game_two_contacts)]
        self.input.anchors.slots.encode(&mut anchors);
        let mut extension=Scratch::<u8,128>::new(anchors.as_bytes().len());
        let size=k::gc_saves_anchors(anchors.as_bytes(),cfg!(exact_game_two_contacts),&mut extension).unwrap();
        input.raw(&extension[..size as usize]);
        let mut scratch=Scratch::<u8,256>::new(input.as_bytes().len());
        let mut pending=Scratch::<u8,256>::new(input.as_bytes().len());
        let size=k::gc_saves_events(input.as_bytes(),5,cfg!(exact_game_two_contacts),true,&mut scratch,&mut pending).unwrap();
        assert_ne!(size,u32::MAX);
        let outbox=world.outbox.borrow();
        let messages=crate::data::encode(&outbox.messages);
        let cues=crate::data::encode(&outbox.cues);
        let caps=self.save_caps();
        let mut tags=vec![0;entries.len()/3];
        let mut dst=vec![0;save_capacity(values.as_bytes().len().saturating_add(shapes.as_bytes().len()).saturating_add(256))];
        loop {
            let result=k::gc_saves_write(self.identity.logic,self.identity.content,
                schema.registration.hz,world.tick,world.seed,shape.as_bytes(),current,setup,allocator.as_bytes(),save_count(schema.saved.len()),&entries,
                shapes.as_bytes(),values.as_bytes(),&omit,COMPRESS,content_bytes,false,&pending[..size as usize],
                &messages,&cues,outbox.digest,&caps,&mut tags,&mut dst).unwrap();
            if result.status==3 {
                dst.resize(save_grow(dst.len(),0).expect("a save fits in 32 bits"),0);
                continue;
            }
            assert_eq!(result.status,0);
            dst.truncate(result.length as usize);
            return dst;
        }
