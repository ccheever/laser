    pub fn update_bound(&mut self,id:u32,wake:bool)->Result<(),StepError>{
        #[cfg(test)]
        self.visit(1);
        let (c,gravity)=self.settings.unwrap();
        if let Some(p)=self.get_mut(id){
            let next=kp::p3_bound_change(p.id.index,&to_box(p.bound),wake,&p.body.loan(),
                &geometry::k_frame(&p.parts),&geometry::k_frame(&p.placed),geometry::k_store(&p.parts),
                p.collider.is_some(),c.dt,c.slop,body::kv(vec3(gravity.acceleration))).unwrap();
            p.body.wake=next.wake;
            p.bound=from_box(next.area);
            body::status(next.status)?;
            if next.install{self.tree.update(next.id,from_box(next.area));}
        }
        Ok(())
    }
