    pub(super) fn repair_set(&mut self,w:&World,key:&EngineKey,old:&mut Vec<u32>,repair:bool)->bool{
        let now=engine::resource_digest::<Shapes3D>(w,key);
        let accepted=w.resource::<SolverDiagnostics>().accepted_shape_table;
        let c=*w.resource::<PhysicsConfig>();
        let prior=self.settings.map_or(c,|p|p.0);
        let plan=kp::p3_repair_plan(self.shape_digest,now,accepted.unwrap_or_default(),
            accepted.is_some(),self.since.is_none(),repair,self.settings.is_some(),prior.slop,c.slop,prior.dt,c.dt).unwrap();
        self.shape_digest=plan.digest;
        self.shape_changed=plan.changed;
        let mut shapes=vec![];
        if plan.shapes{
            w.query::<&ShapeRef>().for_each_entity(|e,_|{
                let previous=self.get(e.index);
                shapes.push(kp::P3ShapeLoan{index:e.index,root:previous.map_or(0,|p|p.body.id.index),
                    present:previous.is_some() as u32});
            });
        }
        let mut marked=vec![];
        if plan.marked{
            let marks=engine::marks(w,key);
            marked.extend(marks.marked_entities(self.since.unwrap()).map(|p|p.0));
        }
        let mut all=vec![];
        if plan.settings==1{all.extend(self.ids());}
        let movers=if plan.settings==2{&self.movers[..]}else{&[]};
        let mut result=vec![0;old.len()+shapes.len()*2+marked.len()+all.len()+movers.len()];
        let n=kp::p3_repair_merge(plan,old,&shapes,shapes.len().try_into().unwrap(),&marked,&all,movers,&mut result).unwrap();
        assert!(n as usize<=result.len());
        old.clear();
        old.extend_from_slice(&result[..n as usize]);
        plan.refresh
    }
    pub(super) fn sort_holds(&mut self){
        let loans:Vec<_>=self.holds.iter().map(|&e|joint_key(EntityKey::from_entity(e))).collect();
        let mut out=vec![0;loans.len()];
        let n=kp::p3_repair_holds(&loans,&mut out).unwrap();
        self.holds.clear();
        self.holds.extend(out[..n as usize].iter().map(|&k|EntityKey{index:(k>>32) as u32,generation:k as u32}.to_entity()));
    }
