use crate::k;
struct Handles<T>{keys:Vec<u32>,values:Vec<T>}
impl<T> Handles<T>{
    fn new()->Self{Self{keys:vec![],values:vec![]}}
    fn op(&mut self,key:u32,op:u32)->Option<usize>{
        let len=self.values.len();
        let result=k::sh_index(key,len as _,op,&mut self.keys).unwrap();
        match result>>32 {
            0=>None,
            4=>{self.keys.push(0);self.op(key,op)}
            _=>Some(result as u32 as usize)
        }
    }
    fn get(&self,key:&u32)->Option<&T>{
        let i=k::sh_lookup(*key,self.values.len() as _,&self.keys).unwrap();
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
