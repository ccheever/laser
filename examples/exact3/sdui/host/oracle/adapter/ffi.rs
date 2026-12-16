use crate::k;
struct Handles<T>{keys:Vec<u32>,values:Vec<T>}
impl<T> Handles<T>{
    fn new()->Self{Self{keys:vec![],values:vec![]}}
    fn op(&mut self,key:u32,op:u32)->Option<usize>{
        let len=self.values.len();
        let result=k::sh_index(key,crate::bridge::count(len).ok()?,op,&mut self.keys).unwrap();
        match result>>32 {
            0=>None,
            4=>{self.keys.push(0);self.op(key,op)}
            _=>Some(result as u32 as usize)
        }
    }
    fn get(&self,key:&u32)->Option<&T>{
        let i=k::sh_lookup(*key,crate::bridge::count(self.values.len()).ok()?,&self.keys).unwrap();
        self.values.get(i as usize)
    }
    fn get_mut(&mut self,key:&u32)->Option<&mut T>{let i=self.op(*key,0)?;Some(&mut self.values[i])}
    fn contains_key(&mut self,key:&u32)->bool{self.op(*key,0).is_some()}
    fn remove(&mut self,key:&u32)->Option<T>{let i=self.op(*key,2)?;Some(self.values.remove(i))}
    fn insert(&mut self,key:u32,v:T){
        if let Some(i)=self.op(key,0){self.values[i]=v;}
        else {let i=self.op(key,1).unwrap(); self.values.insert(i,v);}
    }
    fn values_mut(&mut self)->std::slice::IterMut<'_,T>{self.values.iter_mut()}
}
struct Sheet{state:[u64;6],id:Option<String>}
impl Sheet{
    fn new(height:f32)->Self{
        let mut state=[0;6];
        k::sh_sheet(0,false,height,&mut state).unwrap();
        Self{state,id:None}
    }
    fn set(&mut self,id:Option<&str>,large:bool){
        k::sh_sheet(if id.is_some(){1}else{2},large,0.,&mut self.state).unwrap();
        self.id=id.map(str::to_owned);
    }
}
impl ExactSduiHost{
    fn unmount(&mut self,id:u32)->i32{
        let sub=SubArenaId(id);
        let profile=self.host.arenas.profile(sub);
        let mut done=0;
        let mut ok=true;
        loop{
            done=k::sh_unmount(done,profile.is_some(),ok,self.last_arena_id==Some(id)).unwrap();
            ok=match done {
                1=>self.host.arenas.evict_checked(&mut self.host.session,sub,profile.unwrap()).is_ok(),
                2=>{let _=self.host.acknowledge_committed_revision();true}
                3=>self.host.arenas.unregister(sub).is_ok(),
                4=>{self.widgets.remove(&id);self.remotes.remove(&id);self.pending_widget_events.remove(&id);
                    self.projected_scenes.remove(&id);true}
                5=>{self.last_arena_id=None;true}
                9=>return SDUI_ERR_INVALID_DATA,
                _=>return SDUI_OK
            };
        }
    }
}

#[derive(Default)]
struct Registry {bytes:Vec<u8>,keys:Vec<u64>}
impl Registry {
    fn add(&mut self,name:&str)->Result<(),exact_sdui_wire::WireError>{
        let (p,n)=(self.bytes.len(),self.keys.len());
        crate::bridge::extent(p,name.len())?;
        crate::bridge::extent(n,1)?;
        self.bytes.resize(p+name.len(),0);
        self.keys.push(0);
        let new=k::sh_register(crate::bridge::count(p)?,crate::bridge::count(n)?,name.as_bytes(),&mut self.bytes,&mut self.keys).unwrap() as usize;
        self.keys.truncate(new);
        self.bytes.truncate(p+(new-n)*name.len());
        Ok(())
    }
    fn names(&self)->Vec<String>{
        self.keys.iter().map(|&v|String::from_utf8(crate::bridge::span(&self.bytes,v).to_vec()).unwrap()).collect()
    }
}
impl ExactSduiHost {
    fn register(&mut self,actions:bool,name:&str)->Result<(),exact_sdui_wire::WireError>{
        let live=crate::bridge::count(self.remotes.values.len())?;
        crate::bridge::extent(live as usize,1)?;
        for i in 0..=live+1 {
            match k::sh_broadcast(actions,i,live).unwrap(){
                0=>break,
                1=>self.registered_components.add(name)?,
                2=>self.allowed_actions.add(name)?,
                3=>{self.remotes.values[i as usize-1].registered_components.insert(name.to_owned());}
                4=>{self.remotes.values[i as usize-1].allowed_actions.insert(name.to_owned());}
                _=>unreachable!()
            }
        }
        Ok(())
    }
    fn mount(&mut self,arena:u32,id:u64,hash:u64,frame:&[u8],fallback:&str)->i32{
        let existing=self.widgets.contains_key(&arena);
        let quota=SubArenaQuota::SANDBOXED_DEFAULT;
        let mut done=0;
        let mut rc=0;
        let mut quarantine=false;
        let mut outcome=None;
        let mut pending=None;
        loop {
            let req=k::sh_install(done,rc,existing,quarantine).unwrap();
            match req {
                1=>{
                    let mut region=WidgetRegion::new(SubArenaId(arena),id,hash,fallback);
                    match region.mount_skeleton_frame(&mut self.host,frame,quota) {
                        Ok(v)=>{outcome=Some(v);quarantine=matches!(region.state,WidgetRenderState::FallbackQuarantined{..});}
                        Err(e)=>rc=e as u32+1
                    }
                    pending=Some(region);
                }
                2=>match self.widgets.get_mut(&arena).unwrap().remount_preserving(&mut self.host,id,hash,frame,fallback,quota){
                    Ok(Ok(v))=>outcome=Some(v),
                    Ok(Err(_))=>quarantine=true,
                    Err(e)=>rc=e as u32+1,
                }
                3=>{let _=self.host.acknowledge_and_bless(id,hash);}
                4=>{self.pending_widget_events.remove(&arena);}
                5=>{let v=outcome.take().unwrap();self.record_projection(arena,&v.rendered_texts,&v.projected);}
                6=>self.widgets.insert(arena,pending.take().unwrap()),
                _=>return req
            }
            done=req as u32;
        }
    }
}

struct Mounted {
    region: WidgetRegion,
    sizes: [u32;2],
    event: Vec<u8>,
}
impl std::ops::Deref for Mounted {
    type Target=WidgetRegion;
    fn deref(&self)->&WidgetRegion{&self.region}
}
impl std::ops::DerefMut for Mounted {
    fn deref_mut(&mut self)->&mut WidgetRegion{&mut self.region}
}
impl Mounted {
    fn queue(&mut self,action:&str,payload:&str)->i32{
        let extent=6+action.len()+payload.len();
        if extent>self.event.len(){self.event.resize(extent,0);}
        k::sh_pending(1,action.as_bytes(),payload.as_bytes(),0,true,&mut self.sizes,&mut self.event).unwrap()
    }
    fn clear(&mut self){
        k::sh_pending(0,b"",b"",0,true,&mut self.sizes,&mut self.event).unwrap();
    }
}
