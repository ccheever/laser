    fn row(&mut self,scope:Option<ViewId>,owner:&Owner,model:Option<u64>)->Option<u32>{
        let key=(scope,owner.clone());
        let old=self.palettes.borrow().find(scope,owner).map(|i|i as u32);
        let slot=self.palettes.borrow_mut().row(scope,owner,model);
        let host=index(&self.hosts,&key).ok();
        let todo=k::g3_socket_row(old.unwrap_or(u32::MAX),slot.unwrap_or(u32::MAX),host.is_some(),
            host.is_some_and(|i|self.hosts[i].model!=model),self.find(&key).is_ok()).unwrap();
        for (bit,s) in [(1,old),(2,slot)]{
            if todo&bit!=0 {
                for view in &mut self.views {
                    if visible(scope,view.id){insert(&mut view.reset,s.unwrap());}
                }
            }
        }
        if todo&4!=0 {self.hosts[host.unwrap()].model=model;self.invalidate(&key);}
        if todo&8!=0 {self.queue_host(&key);}
        if todo&16!=0 {insert(&mut self.pending,key.clone());self.dirty(&key);}
        slot
    }
    fn stand(&mut self,scope:Option<ViewId>,owner:&Owner,blended:bool){
        let key=(scope,owner.clone());
        let prev=self.find(&key).ok();
        if k::g3_socket_stand(prev.is_some(),prev.is_some_and(|i|self.rows[i].stand_blended),blended).unwrap(){
            let row=&mut self.rows[prev.unwrap()];
            row.stand_blended=blended;
            row.sampled=None;
            insert(&mut self.pending,key);
        }
    }
    fn sync(&mut self,c:&Changes<'_>,out:&mut Records<'_>){
        self.palettes.borrow_mut().sync(c,out);
        let scope=out.view();
        for (owner,_) in c.of::<Animate>(){self.queue_host(&(scope,owner.clone()));}
        if k::g3_socket_change(c.arrival(),false,false,false).unwrap()&1!=0 {
            for (owner,look) in c.of::<crate::ModelLook>() {
                let req=k::g3_socket_change(c.arrival(),look.is_some(),c.starts_over(),false).unwrap();
                if req&2!=0 {self.pose((scope,owner.clone()),c.pose(owner),c.tick(),req&4!=0);}
            }
            for (owner,pose) in c.changed_poses(){
                let broken=matches!(owner,Owner::Entity(e) if c.breaks().contains(e));
                let req=k::g3_socket_change(c.arrival(),false,c.starts_over(),broken).unwrap();
                self.pose((scope,owner.clone()),*pose,c.tick(),req&4!=0);
            }
        }
        for (owner,look) in c.of::<AtJoint>(){
            let key=(scope,owner.clone());
            let old=self.find(&key).ok();
            let remove=k::g3_socket_sync(old.is_some(),false,false,c.arrival(),false).unwrap();
            if remove&1!=0 {
                let old=self.rows.remove(old.unwrap());
                erase(&mut self.pending,&key);
                let prior=host_key(&old.look);
                let h=self.host(prior.clone());
                erase(&mut self.hosts[h].children,&key);
                self.retire(&prior);
            }
            let host=look.map(host_key);
            let fresh=host.as_ref().is_some_and(|k|index(&self.hosts,k).is_err());
            let slot=self.palettes.borrow().find(scope,owner);
            let action=k::g3_socket_sync(false,look.is_some(),fresh,c.arrival(),slot.is_some()).unwrap();
            if action&2!=0 {
                let host=host.unwrap();
                let h=self.host(host.clone());
                insert(&mut self.hosts[h].children,key.clone());
                if action&4!=0 {
                    let p=self.palettes.borrow();
                    self.hosts[h].model=p.find(host.0,&host.1).map(|i|p.models[p.instances[i].as_ref().unwrap().model].handle);
                    drop(p);
                    if action&8!=0{self.pose(host.clone(),c.pose(&host.1),c.tick(),true);}
                    insert(&mut self.fresh_hosts,host.clone());
                }
                self.queue_host(&host);
                let i=self.find(&key).unwrap_err();
                self.rows.insert(i,Socket{key:key.clone(),look:look.unwrap().clone(),stand_blended:false,
                    node:None,sampled:None,matrix:None,error:None});
                insert(&mut self.pending,key.clone());
            }
            if action&16!=0 {
                for view in &mut self.views {
                    if visible(scope,view.id){insert(&mut view.reset,slot.unwrap() as u32);}
                }
            }
            if action&32!=0 {self.dirty(&key);self.invalidate(&key);}
        }
