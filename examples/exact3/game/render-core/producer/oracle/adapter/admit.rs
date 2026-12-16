        let r=&mut self.registered;
        let descriptor=pipeline.descriptor(r.book.used);
        r.descriptors.resize(r.book.used as usize+1,Default::default());
        let issuer=k::RcRegistrar {producer:r.header.owner,epoch:r.header.renderer};
        let slot=k::rc_pipeline_register(&mut r.book,&mut r.descriptors,issuer,&descriptor,false,false).unwrap();
        let id=u32::try_from(slot).expect("admitted pipeline");
        r.pipelines.push(pipeline);
        PipelineId(id)
    }

    pub fn multi_post(&mut self) {
        k::rc_post_multi(&mut self.registered.hooks).unwrap();
    }
    pub fn post_steps<const LIT: bool>(&mut self) {
        k::rc_post_install(&mut self.registered.hooks,LIT,true).unwrap();
    }
