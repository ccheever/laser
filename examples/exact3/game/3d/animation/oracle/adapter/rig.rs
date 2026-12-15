    fn pair(&mut self, i:usize) {
        let s=self.instances[i].as_mut().unwrap();
        let model=&self.models[s.model];
        let reset=k::g3_animation_invalidate(s.revision,true,false,model.record.is_some()).unwrap();
        s.revision=reset.completed;
        s.sampled=None;
        s.error=[None;2];
        if reset.detail&4!=0 {s.rows.clone_from(&model.rest);}
        if let Some(clips)=s.clips {
            let bytes=model.record.as_ref().map_or(&[][..],|v|v.bytes());
            for (side,clocks) in clips.states().into_iter().enumerate() {
                let mut request=[0u64;6];
                let mut n=0;
                for item in clocks.at(0.) {
                    request[n]=item.id;
                    request[n+1]=item.length.into();
                    n+=2;
                }
                let r=g3_native::g3_animation_pair(bytes,&model.spans,model.arrived,true,&request[..n],&mut s.paired[side]).unwrap();
                s.error[side]=match r {
                    0=>None,1=>Some("A-animate-motion"),2=>Some("A-animate-clip"),3=>Some("A-animate-length"),
                    _=>unreachable!("invalid paired storage"),
                }
            }
        }
        let playing=g3_native::g3_animation_playing(model.record.is_some(),s.clips.is_some_and(|c|c.active()),s.error[0].is_some() as u32,s.error[1].is_some() as u32).unwrap();
        self.active(i,playing);
        self.dirty(i);
    }
