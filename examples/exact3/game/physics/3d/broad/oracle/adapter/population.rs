    fn totals(&self)->kp::P3Population{
        kp::P3Population{bodies:self.bodies as u64,colliders:self.colliders as u64,swept:self.swept_colliders as u64}
    }
    fn publish_counts(&mut self,t:kp::P3Population){
        self.bodies=t.bodies as usize;
        self.colliders=t.colliders as usize;
        self.swept_colliders=t.swept as usize;
    }
    pub(super) fn retire_proxy(&mut self,p:&Proxy,id:u32){
        let key=pack_key(p.id);
        let root=pack_key(p.body.id);
        let totals=kp::p3_population_change(&self.totals(),false,key,root,p.collider.is_some(),
            p.body.rigid.ccd_mode as u32).unwrap();
        self.publish_counts(totals);
        if kp::p3_population_child(key,root).unwrap(){self.change_child(p.body.id.index,id,false);}
    }
    pub(super) fn install_proxy(&mut self,w:&World,p:&mut Proxy,prior:Option<EntityKey>,
        repair:bool,rebuild:bool,slop:f32){
        let id=p.id.index;
        let root=p.body.id.to_entity();
        let active=w.get::<KinematicTarget>(root).map_or(0,|row|row.active);
        let plan=kp::p3_proxy_plan(&self.totals(),prior.map_or(0,pack_key),prior.is_some(),
            pack_key(p.id),pack_key(p.body.id),p.collider.is_some(),p.body.rigid.ccd_mode as u32,
            p.body.rigid.motion_kind as u32,active,p.body.target.is_some(),p.body.awake(),
            p.body.endpoint_moves,repair,rebuild,self.held(&p.body)).unwrap();
        if plan.support{self.walk.push(root.index);}
        p.body.wake=plan.wake;
        if plan.hold{self.holds.push(root);}
        if plan.rest{
            p.bound=p.resting_bound(slop);
            self.tree.update(id,p.bound);
        }
        if plan.mover{self.movers.push(id);}
        if plan.child{self.change_child(root.index,id,true);}
        self.publish_counts(plan.totals);
        if plan.drop{self.collider_keys.remove(&prior.unwrap());}
        if plan.put{self.collider_keys.insert(p.id,());}
    }
