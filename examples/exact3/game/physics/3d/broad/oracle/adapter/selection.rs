    pub(super) fn select_rows(&self,w:&World,key:&EngineKey,current:bool,rebuild:bool,
        old:&mut Vec<u32>)->Result<(),StepError>{
        let digest=if current && self.since.is_some() && !rebuild{
            engine::resource_digest::<Shapes3D>(w,key)
        }else{self.shape_digest};
        let mode=kp::p3_selection_mode(self.since.is_some(),current,rebuild,digest,self.shape_digest).unwrap();
        let (mut first,mut second,mut shapes)=(vec![],vec![],vec![]);
        let extra=match mode{
            0|3=>{
                w.query::<&RigidBody3D>().for_each_entity(|e,_|first.push(e.index));
                w.query::<&Collider>().for_each_entity(|e,_|second.push(e.index));
                &self.retry
            }
            1|2=>{
                self.edited(w,key,self.since.unwrap(),&mut first,&mut second,&mut vec![]).1?;
                if mode==2{w.query::<&ShapeRef>().for_each_entity(|e,_|shapes.push(e.index));}
                &shapes
            }
            _=>unreachable!()
        };
        old.resize(first.len()+second.len()+extra.len(),0);
        let n=kp::p3_selection_names(mode,&first,&second,extra,old).unwrap();
        assert_ne!(n,u32::MAX);
        old.truncate(n as usize);
        if mode==0{Self::default().expand(w,key,old)}else{self.expand(w,key,old)}
    }
    pub(super) fn live_proxy(w:&World,marks:&engine::Marks<'_>,id:u32)->Option<Entity>{
        let e=marks.entity(id);
        let live=kp::p3_selection_live(e.is_some(),e.is_some_and(|x|w.has::<RigidBody3D>(x)),
            e.is_some_and(|x|w.has::<Collider>(x))).unwrap();
        e.filter(|_|live)
    }
