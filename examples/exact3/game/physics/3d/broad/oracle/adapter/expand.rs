    pub(crate) fn expand(
        &self, w:&World, key:&EngineKey, old:&mut Vec<u32>,
    )->Result<(),StepError>{
        let marks=engine::marks(w,key);
        let mut rows=Vec::with_capacity(old.len());
        let mut failures=Vec::with_capacity(old.len());
        for &id in old.iter(){
            let previous=self.get(id).map_or(u32::MAX,|p|p.body.id.index);
            let entity=marks.entity(id).filter(|&e|
                kp::p3_expand_owner(w.has::<Collider>(e),w.has::<RigidBody3D>(e)).unwrap());
            let result=entity.map_or(Ok(None),|e|Self::owner(w,e));
            let current=result.as_ref().ok().and_then(|opt|opt.as_ref()).map_or(u32::MAX,|pair|pair.0.index);
            rows.push(kp::P3ExpansionEdge{id,previous,current,failed:result.is_err() as u32});
            failures.push(result.err());
        }
        old.resize(rows.len().saturating_mul(3).min(u32::MAX as usize),0);
        let mut state=kp::p3_expand_begin(&rows,rows.len().try_into().unwrap(),old).unwrap();
        assert_eq!(state.valid,1);
        let mut walk=Vec::new();
        let mut live=Vec::new();
        while state.cursor<state.roots || state.depth!=0 {
            let id=kp::p3_expand_select(&state,old,&walk).unwrap();
            let item=marks.entity(id);
            let rigid=item.is_some_and(|e|w.has::<RigidBody3D>(e));
            let saved=if state.depth==0 {self.children(id)}else{Vec::new()};
            live.clear();
            if kp::p3_expand_descend(state.depth,rigid).unwrap() {
                if let Some(e)=item {live.extend(w.children(e).map(|x|x.index));}
            }
            let space=state.count as usize+saved.len()+1;
            if old.len()<space {old.resize(space,0);}
            let depth=state.depth as usize+live.len();
            if walk.len()<depth {walk.resize(depth,0);}
            state=kp::p3_expand_step(&state,rigid,&saved,&live,old,&mut walk).unwrap();
            assert_eq!(state.valid,1);
        }
        let n=kp::p3_expand_finish(&state,old).unwrap();
        assert!(n<=state.count);
        old.truncate(n as usize);
        match failures.get_mut(state.refused as usize).and_then(Option::take){
            Some(error)=>Err(error),
            None=>Ok(()),
        }
    }
