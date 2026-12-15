        let any=has(self.seeds(),Seed::AnyStep);
        let plane=if has(self.seeds(),Seed::StepUnprojected){kv(Vec3::ZERO)}else{self.plane_k()};
        let mut s=k::kin_step_new(kv(p),kv(forward),plane,base,self.c.step,any).unwrap();
        let mut answer=Vec3::ZERO;
        let mut contact:Option<Hit>=None;
        let mut room=self.c.skin;
        loop{
            let p=rv(s.position);
            let v=rv(s.vector);
            let mut found=false;
            match s.action {
                0=>return None,
                1=>{
                    if s.stage!=1 || !has(self.seeds(),Seed::CeilingIgnored){
                        (contact,room)=self.first(p,v);
                    }
                    found=contact.is_some();
                }
                2=>answer=self.commit(p,v,s.room),
                3=>found=self.supports(&contact.unwrap()),
                4=>return Some(p),
                _=>unreachable!()
            }
            s=k::kin_step(&s,kv(answer),&self.c.value(),contact.map_or(0.0,|h|h.distance),
                room,contact.map_or(0.0,|h|h.point.y),found,any,has(self.seeds(),Seed::NeverRests)).unwrap();
        }
