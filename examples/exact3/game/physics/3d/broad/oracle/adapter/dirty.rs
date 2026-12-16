    fn sort_indices(ids:&mut Vec<u32>){
        let n=kp::p3_dirty_unique(ids).unwrap();
        ids.truncate(n as usize);
    }
    pub(super) fn collect_dirty(w:&World,marks:&engine::Marks<'_>,links:&[u32],poses:&[u32],old:&mut Vec<u32>){
        let mut stack=vec![0;links.len()+poses.len()];
        let mut state=kp::p3_dirty_begin(links,poses,old.len().try_into().unwrap(),&mut stack).unwrap();
        assert_eq!(state.valid,1);
        let mut children=vec![];
        while state.depth!=0{
            let id=kp::p3_dirty_select(state,&stack).unwrap();
            let live=marks.entity(id);
            children.clear();
            if let Some(e)=live{children.extend(w.children(e).map(|c|c.index));}
            let space=state.depth as usize+children.len();
            if stack.len()<space {stack.resize(space,0);}
            if old.len()==state.count as usize{old.push(0);}
            state=kp::p3_dirty_step(state,live.is_some(),&children,&mut stack,old).unwrap();
            assert_eq!(state.valid,1);
        }
        old.truncate(state.count as usize);
    }
    pub(super) fn unchanged_ancestor(&self,w:&World,marks:&engine::Marks<'_>,id:u32)->bool{
        #[cfg(test)]
        let seed=self.unchanged_seed.map_or(0,|v|1+u32::from(v));
        #[cfg(not(test))]
        let seed=0;
        let live=marks.entity(id);
        let action=kp::p3_ancestor_begin(seed,self.rows_current,live.is_some(),self.get(id).is_some(),
            live.is_some_and(|e|w.has::<RigidBody3D>(e)),live.is_some_and(|e|w.has::<Collider>(e))).unwrap();
        if action!=2{return action==1;}
        let mut walk=vec![live.unwrap()];
        while let Some(e)=walk.pop(){
            for child in w.children(e){
                match kp::p3_ancestor_child(w.has::<RigidBody3D>(child),w.has::<Collider>(child)).unwrap(){
                    0=>return false,
                    1=>{}
                    2=>{
                        let previous=self.get(child.index);
                        let now=Self::owner(w,child).ok().flatten();
                        if !kp::p3_ancestor_equal(previous.is_some(),now.is_some(),
                            pack_key(EntityKey::from_entity(child)),previous.map_or(0,|p|pack_key(p.id)),
                            now.map_or(0,|v|pack_key(EntityKey::from_entity(v.0))),
                            previous.map_or(0,|p|pack_key(p.body.id)),
                            &body::kp(now.map_or(Pose::IDENTITY,|v|v.1)),
                            &body::kp(previous.map_or(Pose::IDENTITY,|p|p.inputs.relative))).unwrap(){return false;}
                    }
                    _=>unreachable!()
                }
                walk.push(child);
            }
        }
        true
    }
