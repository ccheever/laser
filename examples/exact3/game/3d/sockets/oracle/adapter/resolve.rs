const ISSUES: [Option<&str>;10] = [
    None, Some("A-socket-offset"), Some("A-socket-scope"), Some("A-socket-cycle"),
    Some("A-socket-chain"), Some("A-socket-host"), Some("A-socket-capacity-increase-instances"),
    Some("A-socket-blended-use-opaque-or-cutout"), Some("A-socket-name"), Some("A-socket-motion")
];
fn xyz(p: Pose)->[f32;10] {
    let (t,q,s)=(p.translation,p.rotation,p.scale);
    [t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z]
}
fn unpack(row:&[f32])->Pose{
    Pose{translation:Vec3::new(row[0],row[1],row[2]),
         rotation:exact_game_core::math::Quat{x:row[3],y:row[4],z:row[5],w:row[6]},
         scale:Vec3::new(row[7],row[8],row[9])}
}
fn values(m:&Option<Matrix>)->&[f32] {
    m.as_ref().map_or(&[],|v|v.0.as_flattened())
}
fn update(h:&mut Host, tick:Tick, reset:bool, pair:bool, input:&[f32])->u32 {
    let current=[xyz(h.before),xyz(h.now)];
    let mut result=[0.;20];
    let req=k::g3_socket_pose(h.revision,h.tick.0,tick.0,reset,pair,current.as_flattened(),input,&mut result).unwrap();
    assert_eq!(req.status,0);
    h.before=unpack(&result);
    h.now=unpack(&result[10..]);
    h.tick=Tick(req.remaining);
    h.revision=req.completed;
    req.detail
}
impl<const ENABLED:bool> Sockets<ENABLED> {
    fn change(&mut self,key:&Key,tick:Tick,reset:bool,pair:bool,input:&[f32]){
        let Ok(i)=self.hosts.binary_search_by(|h|h.key.cmp(key)) else{return};
        let h=&mut self.hosts[i];
        let action=update(h,tick,reset,pair,input);
        if action&1!=0 {for child in &h.children {insert(&mut self.pending,child.clone());}}
        if action&2!=0 {insert(&mut self.moving,key.clone());}
    }
    fn pose_pair(&mut self,key:&Key,before:Pose,now:Pose,tick:Tick){
        self.change(key,tick,false,true,[xyz(before),xyz(now)].as_flattened());
    }
    fn pose(&mut self,key:Key,pose:Pose,tick:Tick,reset:bool){
        self.change(&key,tick,reset,false,&xyz(pose));
    }
    fn evaluate(&mut self,key:&Key,time:(Tick,f32))->Option<Option<Matrix>>{
        let i=self.find(key).ok()?;
        let host=host_key(&self.rows[i].look);
        let offset=xyz(self.rows[i].look.offset);
        let mut p=self.palettes.borrow_mut();
        #[cfg(debug_assertions)]
        {assert!(k::g3_motion_note(&mut p.book,3,1,0).unwrap());}
        let found=p.find(host.0,&host.1);
        let model=p.find(key.0,&key.1).map(|s|&p.models[p.instances[s].as_ref().unwrap().model]);
        let mut issue=k::g3_socket_evaluate(&offset,scope_id(key.0),scope_id(host.0),host==*key,
            self.find(&host).is_ok(),found.is_some(),p.refused.contains_key(key),model.is_some(),
            model.is_some_and(|m|self.blended.binary_search(&m.handle).is_ok()),
            model.is_some_and(|m|m.arrived),self.rows[i].stand_blended).unwrap();
        let row=&mut self.rows[i];
        let mut result=None;
        if issue==0{
            let n=found.unwrap();
            p.evaluate(n,time);
            let instance=p.instances[n].as_ref().unwrap();
            let model=&p.models[instance.model];
            let mut resolved=0;
            if row.node.is_none(){
                let b=model.record.as_ref().map_or(&[][..],|r|r.bytes());
                let req=k::g3_socket_node(b,&model.spans,row.look.name.as_bytes(),model.arrived).unwrap();
                resolved=req.detail;
                if req.status!=0 {row.node=Some(Err(ISSUES[req.status as usize].unwrap()));}
                else if req.detail!=0 {row.node=Some(Ok(req.completed as u32));}
            }
            match row.node {
                Some(Ok(node))=>{
                    let h=&self.hosts[self.hosts.binary_search_by(|h|h.key.cmp(&host)).unwrap()];
                    let prior=row.sampled.map(|(a,b,c,d)|[a,u64::from(b),c,u64::from(d)]);
                    let key=instance.sampled.map_or(0,|s|s.1);
                    let req=k::g3_socket_sample(h.tick.0,time.0.0,h.revision,instance.revision,key,time.1.to_bits(),
                        h.before==h.now,prior.as_ref().map_or(&[][..],|r|&r[..])).unwrap();
                    if req.detail==0 {return Some(row.matrix);}
                    let mut m=Matrix::IDENTITY;
                    let pair=[xyz(h.before),xyz(h.now)];
                    let code=k::g3_socket_matrix(pair.as_flattened(),instance.rows[node as usize].0.as_flattened(),
                        &offset,req.completed as u32,m.0.as_flattened_mut()).unwrap();
                    assert_eq!(code,0);
                    row.sampled=Some((instance.revision,key,h.revision,req.remaining as u32));
                    result=Some(m);
                }
                Some(Err(code))=>issue=ISSUES.iter().position(|&s|s==Some(code)).unwrap() as u32,
                None=>{}
            }
            #[cfg(debug_assertions)]
            {assert!(k::g3_motion_note(&mut p.book,4,u64::from(resolved),u64::from(result.is_some())).unwrap());}
        }
        drop(p);
        let old=ISSUES.iter().position(|&v|v==row.error).unwrap() as u32;
        let changed=k::g3_socket_changed(values(&row.matrix),values(&result),old,issue).unwrap();
        row.matrix=result;
        row.error=ISSUES[issue as usize];
        if changed {self.dirty(key);}
        Some(result)
    }
}
