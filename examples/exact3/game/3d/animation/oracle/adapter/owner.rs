    fn defer(&mut self,slot:u32,scope:Option<ViewId>,owner:&Owner,look:&crate::ModelLook,payload:PayloadId){
        let at=seek(&self.refused.0,scope,owner);
        match k::g3_animation_wait(1,slot,self.capacity,at.is_ok(),false,false).unwrap(){
            1=>self.refused.0.insert(at.unwrap_err(),((scope,owner.clone()),(look.clone(),payload))),
            2=>self.refused.0[at.unwrap()].1=(look.clone(),payload),
            _=>{}
        }
    }
    fn retry(&mut self)->Option<Waiting>{
        (k::g3_animation_wait(3,0,0,false,!self.free.is_empty(),self.refused.len()!=0).unwrap()==4)
            .then(||self.refused.0.remove(0))
    }
    fn row(&mut self,scope:Option<ViewId>,owner:&Owner,model:Option<u64>)->Option<u32>{
        let key=(scope,owner.clone());
        let at=seek(&self.keys,scope,owner);
        self.refused.remove(&key);
        let old=at.ok().map(|j|self.keys[j].1);
        let previous=old.map_or(u32::MAX,|i|self.instances[i].as_ref().unwrap().model as u32);
        let model=model.map_or(u32::MAX,|h|self.models.binary_search_by_key(&h,|m|m.handle).unwrap() as u32);
        let n=self.free.len();
        self.free.push(0);
        let q=k::g3_animation_slot(old.map_or(u32::MAX,|i|i as u32),previous,model,self.instances.len() as u32,self.capacity,n as u32,&mut self.free).unwrap();
        assert_eq!(q.status,0);
        self.free.truncate(q.remaining as usize);
        let i=q.completed as usize;
        match q.detail {
            1=>{
                self.keys.remove(at.unwrap());
                self.active(i,false);
                self.instances[i]=None;
                for view in &mut self.views {
                    view.dirty.retain(|&v|v as usize!=i);
                    if let Some(v)=view.drawn.get_mut(i){*v=None;}
                    if let Some(v)=view.marked.get_mut(i){*v=false;}
                }
                return None
            }
            2=>{
                if i==self.instances.len(){self.instances.push(None);}
                let clips=seek(&self.playback,scope,owner).ok().map(|n|self.playback[n].1);
                self.instances[i]=Some(Instance{scope,owner:owner.clone(),model:model as usize,clips,paired:[[0;3];2],error:[None;2],rows:self.models[model as usize].rest.clone(),revision:0,sampled:None});
                self.keys.insert(at.unwrap_err(),(key,i));
                self.pair(i);
            }
            3=>{self.instances[i].as_mut().unwrap().model=model as usize;self.pair(i);}
            _=>{}
        }
        (q.completed!=u32::MAX as u64).then_some(i as u32)
    }
    fn sync(&mut self,c:&Changes<'_>,out:&mut Records<'_>){
        for (owner,value) in c.of::<Animate>(){
            let view=out.view();
            let pos=seek(&self.playback,view,owner);
            let clips=value.map(|v|v.0);
            match k::g3_animation_playback(pos.is_ok(),clips.is_some()).unwrap(){
                1=>self.playback.insert(pos.unwrap_err(),((view,owner.clone()),ClockPair::new(clips.unwrap(),c.tick()))),
                2=>self.playback[pos.unwrap()].1.set(clips.unwrap(),c.tick(),c.starts_over()),
                3=>{self.playback.remove(pos.unwrap());}
                _=>{}
            }
            let next=seek(&self.playback,view,owner).ok().map(|n|self.playback[n].1);
            if let Some(i)=self.find(view,owner){
                let curr=self.instances[i].as_mut().unwrap();
                if curr.clips!=next {curr.clips=next;self.pair(i);}
            }
        }
    }
