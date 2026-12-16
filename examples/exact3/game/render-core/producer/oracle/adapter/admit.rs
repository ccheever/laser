        let r=&mut self.registered;
        let descriptor=pipeline.descriptor(r.book.used);
        r.descriptors.resize(r.book.used as usize+1,Default::default());
        let issuer=k::RcRegistrar {producer:r.header.owner,epoch:r.header.renderer};
        let slot=k::rc_pipeline_register(&mut r.book,&mut r.descriptors,issuer,&descriptor,false,false).unwrap();
        let id=u32::try_from(slot).expect("admitted pipeline");
        r.pipelines.push(pipeline);
        PipelineId(id)
    }

    fn use_post(&mut self, tag:u32) {
        self.registered.post=Some(match tag {
            1=>&crate::post::HOOKS,2=>&crate::post::LIT,
            3=>&crate::post::MULTI,4=>&crate::post::MULTI_LIT,
            _=>unreachable!(),
        });
    }
    pub fn multi_post(&mut self) {
        let tag=k::rc_post_multi(&mut self.registered.hooks).unwrap();
        self.use_post(tag);
    }
    pub fn post_steps<const LIT: bool>(&mut self) {
        let tag=k::rc_post_install(&mut self.registered.hooks,LIT,true).unwrap();
        self.use_post(tag);
    }

