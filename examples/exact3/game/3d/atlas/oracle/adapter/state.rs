struct ViewCache{pending:Vec<u8>,uploaded:Vec<u8>}
#[doc(hidden)]
pub struct State{
    config:LocalShadows, bank:Vec<u32>, loans:Vec<RowKey>, ids:Vec<u32>,
    views:Vec<ViewCache>, work:k::G3LocalShadowWork, seed:u32,
}
impl State {
    fn new(config:LocalShadows)->Self{
        Self{config,bank:vec![0;4],loans:vec![],ids:vec![0],views:vec![],work:Default::default(),seed:0}
    }
    fn commit(&mut self,edits:&[u32],tick:u64,reset:bool,forget:Option<ViewId>){
        let mut keys=vec![];
        let mut bytes=vec![];
        for key in &self.loans{write_key(key,&mut keys,&mut bytes);}
        self.bank.resize(4+25*self.loans.len(),0);
        match k::g3_atlas_sync(&keys,&bytes,edits,tick,reset,forget.is_some(),forget.map_or(0,|v|v.0),&mut self.bank).unwrap(){
            0=>(),
            1=>panic!("L-shadow-range: shadowed Lamp/Spot requires finite range > 0.05"),
            2=>panic!("L-shadow-spot-cone: shadowed Spot requires outer <= 80 deg ({MAX_SPOT_OUTER} rad)"),
            _=>unreachable!()
        }
        self.loans=self.bank[4..].chunks_exact(25).take(self.bank[0] as usize).map(|r|self.loans[r[0] as usize].clone()).collect();
    }
    fn cache(&mut self,v:ViewId)->&mut ViewCache {
        self.ids.resize(self.views.len()+2,0);
        let index=k::g3_lamp_view(v.0,false,&mut self.ids).unwrap() as usize;
        let size=k::g3_atlas_register(&self.config.raw(),0,0,0).unwrap().count;
        self.views.resize_with(self.ids[0] as usize,||ViewCache{pending:vec![0;size as usize],uploaded:vec![]});
        &mut self.views[index]
    }
}
fn sync_local_shadows(state:&mut State,changes:&Changes<'_>,out:&mut Records<'_>){
    let scope=out.view();
    let mut edits=vec![];
    let mut add=|o:&Owner,part,kind,present:bool,range:f32,outer:f32,pose:Pose|{
        state.loans.push((scope,o.clone(),part));
        edits.extend([kind,present as u32,range.to_bits(),outer.to_bits()]);
        edits.extend(endpoint(pose));
    };
    for (o,v) in changes.of::<LampShadow>(){add(o,0,0,v.is_some(),0.,0.,Pose::IDENTITY);}
    for (o,v) in changes.of::<Lamp>(){add(o,LAMP_PART,1,v.is_some(),v.map_or(0.,|l|l.range),0.,v.map_or(Pose::IDENTITY,|_|changes.pose(o)));}
    for (o,v) in changes.of::<Spot>(){add(o,SPOT_PART,2,v.is_some(),v.map_or(0.,|l|l.lamp.range),v.map_or(0.,|l|l.outer),v.map_or(Pose::IDENTITY,|_|changes.pose(o)));}
    for (o,p) in changes.changed_poses(){add(o,0,3,true,0.,0.,*p);}
    state.commit(&edits,changes.tick().0,changes.starts_over(),None);
}
fn fit_local_shadows(state:&mut State,lamps:&mut Lamps,at:&FrameAt,shadows:Option<Shadows>,mut socket:Option<&mut SocketLookup<'_>>,out:&mut Fitted<'_>){
    let cam=at.camera.pose.translation;
    let mut lights=Vec::new();
    for (i,(key,row)) in state.loans.iter().zip(state.bank[4..].chunks_exact(25)).enumerate(){
        if !k::g3_atlas_visit(row,key.0.is_some(),key.0.map_or(0,|v|v.0),at.view.0).unwrap(){continue}
        let mat=socket.as_deref_mut().and_then(|f|f(key.0,&key.1));
        let reply=match mat{None=>0,Some(None)=>1,Some(Some(_))=>2};
        let mut light=[0;16];
        match k::g3_atlas_pose(row,i as u32,at.phase.to_bits(),reply,mat.as_ref().and_then(|m|m.as_ref()).map_or(&[][..],|m|m.0.as_flattened()),&mut light).unwrap(){
            1=>lights.extend(light),2=>(),_=>unreachable!()
        }
    }
    let (n,size)=shadows.map_or((0,0),|s|(s.cascades,s.size));
    let reg=k::g3_atlas_register(&state.config.raw(),n,size,n).unwrap();
    let mut work=vec![0;1+3*(state.config.max_tiles as usize+lights.len()/16)];
    let mut rects=vec![0;4*state.config.max_tiles as usize];
    let mut bytes=vec![0;reg.count as usize];
    state.work=k::g3_local_shadows_fit(&state.config.raw(),&[cam.x,cam.y,cam.z].map(f32::to_bits),&lights,&mut work,&mut rects,&mut bytes).unwrap();
    assert_ne!(state.work.tiles_allocated,u32::MAX);
    for (b,r) in bytes.chunks_exact(96).zip(rects.chunks_exact(4)).take(state.work.tiles_allocated as usize){
        let m=std::array::from_fn(|j|f32::from_le_bytes(b[4*j..4*j+4].try_into().unwrap()));
        out.push_tile(reg.target as usize,m,r.try_into().unwrap());
    }
    lamps.shadow_tiles=work[1..].chunks_exact(3).take(work[0] as usize).map(|a|(state.loans[a[0] as usize].clone(),[a[1],a[2]].map(f32::from_bits))).collect();
    state.cache(at.view).pending=bytes;
}
fn frame_local_shadows(state:&mut State,at:&FrameAt,out:&mut FrameData<'_>){
    let cache=state.cache(at.view);
    let binding=k::g3_atlas_frame(out.fresh(),&cache.pending,&cache.uploaded).unwrap();
    if binding!=0 {out.write(binding,0,&cache.pending);cache.uploaded.clone_from(&cache.pending);}
}
