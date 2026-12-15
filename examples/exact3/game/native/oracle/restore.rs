use std::cell::Cell;
thread_local!{
    static FAIL:Cell<u32>=const{Cell::new(0)};
    static FLAGS:Cell<u32>=const{Cell::new(0)};
    static TRACE:Cell<u64>=const{Cell::new(0)};
}
fn flag(i:u32)->bool{FLAGS.get()&(1<<i)!=0}
fn step(i:u32)->Result<(),String>{
    TRACE.set(TRACE.get()*10+u64::from(i));
    if i==FAIL.get()||i==4&&FAIL.get()>=7{Err("bad".into())}else{Ok(())}
}
struct DirectoryStore;
const SAVE:&str="save";
impl DirectoryStore{
    fn open(_: &())->Result<Self,String>{step(1)?;Ok(Self)}
    fn get(&self,_:&str)->Result<Option<Vec<u8>>,String>{step(2)?;Ok(flag(1).then(Vec::new))}
    fn drop(&mut self,_:&str)->Result<(),String>{step(7)}
}
mod held{
    pub fn kept_parts(_: &[u8])->Result<(&[u8],&[u8]),String>{
        super::step(3)?;
        Ok((if super::flag(2){b""}else{b"x"},&[]))
    }
}
mod exact_game_session{
    pub type Bindings=u32;
    pub struct PlayerSettings;
    impl PlayerSettings{
        pub fn decode(_:&[u8])->Result<Self,String>{super::step(4)?;Ok(Self)}
        pub fn bindings(&self)->Option<&u32>{super::flag(3).then_some(&2)}
    }
}
struct Restored{store:Option<DirectoryStore>,bindings:Option<u32>,refusal:Option<String>}
struct Session;
impl Session{
    fn load(&mut self,_:&[u8])->Result<(),String>{step(5)}
    fn restore_settings(&mut self,_:exact_game_session::PlayerSettings)->Result<(),String>{step(6)}
}
struct Start{store:Option<()>}
impl Start{
    fn session(&self,_:Option<()>)->Result<Session,String>{step(8)?;Ok(Session)}
    // RESTORE
}
fn main(){
    for flags in [0,1,3,7,11,15]{
        for fault in 0..9{
            TRACE.set(0);
            FLAGS.set(flags);
            FAIL.set(fault);
            let start=Start{store:flag(0).then_some(())};
            let outcome=match start.restore(&mut Session,Some(1)){
                Err(_)=>12,
                Ok(r)=>{
                    assert_eq!(r.store.is_some(),flag(0));
                    if r.refusal.is_some(){assert_eq!(r.bindings,Some(1));11}
                    else if r.bindings==Some(1){9}else{10}
                }
            };
            println!("restore {} {} {} {fault} {} {outcome}",flag(0),flag(1),flag(2),TRACE.get());
        }
    }
}
