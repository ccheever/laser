        let mut s=k::kin_slide_new(kv(p),kv(motion),self.plane_k(),across).unwrap();
        let mut answer=Vec3::ZERO;
        let mut distance=0.0;
        let mut room=0.0;
        let mut found=false;
        let mut contact:Option<Hit>=None;
        loop {
            s=k::kin_slide(&s,self.plane_k(),kv(answer),distance,room,self.least,self.cos,
                found,base.is_some(),has(self.seeds(),Seed::SlopeLoose),
                has(self.seeds(),Seed::NeverRests),has(self.seeds(),Seed::NoSlide)).unwrap();
            p=rv(s.position);
            if s.hit!=0 {hit.get_or_insert(contact.unwrap().entity);}
            match s.action {
                0=>return p,
                1=>{
                    let left=rv(s.left);
                    (contact,room)=if has(self.seeds(),Seed::FixedReach) {
                        let dir=rv(s.dir);
                        let skin=self.c.skin;
                        let h=self.view.sweep(&self.cast(p,dir*(s.length+16.0*skin),self.body));
                        (h.map(|mut h|{
                            let cos= -dir.dot(h.normal);
                            let back=if cos>0.0 {skin/cos} else {f32::INFINITY};
                            h.distance=exact_game_core::data::refusal::clamp_f32(h.distance-back,0.0,s.length);
                            h
                        }),skin)
                    }else{self.first(p,left)};
                    found=contact.is_some();
                    if let Some(h)=contact {answer=h.normal;distance=h.distance;}
                }
                2=>answer=self.commit(p,rv(s.to),s.room),
                3=>found=self.supports(&contact.unwrap()),
                4=>{
                    let q=self.step(p,rv(s.to),base.unwrap());
                    found=q.is_some();
                    answer=q.unwrap_or_default();
                }
                _=>unreachable!()
            }
        }
