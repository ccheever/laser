        let p=match self.out(start) {
            Ok(v)=>v,
            Err(inside)=>return (start,Walked{moved:Vec3::ZERO,grounded:false,ground:None,normal:Vec3::ZERO,hit:None,inside:Some(inside)})
        };
        let mut s=k::kin_walk_new(kv(start),kv(p),kv(motion)).unwrap();
        let mut hit=None;
        let mut ground=None;
        loop {
            let p=rv(s.position);
            let v=rv(s.vector);
            let answer=match s.action {
                0=>return (p,Walked{moved:v,grounded:ground.is_some(),ground:ground.map(|h:Hit|h.entity),
                    normal:rv(s.normal),hit,inside:None}),
                1|5=>{
                    ground=self.ground(if s.action==5 {rv(s.snapped)} else {p});
                    ground.map_or(Vec3::ZERO,|h|h.normal)
                }
                2=>self.slide(p,v,(s.on!=0).then_some(s.base),true,&mut hit),
                3=>self.slide(p,v,None,false,&mut hit),
                4=>self.slide(p,v,None,false,&mut None),
                _=>unreachable!()
            };
            s=k::kin_walk(&s,kv(answer),self.plane_k(),ground.is_some(),
                ground.is_some_and(|h|self.walkable(h.normal)),ground.map_or(0.0,|h|h.point.y),self.c.snap).unwrap();
        }
