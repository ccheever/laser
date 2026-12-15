use super::*;
use exact_game_core::engine::EngineKey;
use std::any::Any;
use game_k::shape::{SpaceMeter,game_space_meter};
struct Meter([EngineKey;1]);
fn request(op:u32)->SpaceMeter{
    let r=game_space_meter(op,0,&mut []).unwrap();
    assert!(r.ok);
    r
}
impl Capability for Meter{
    fn name(&self)->&'static str{
        static NAME:std::sync::OnceLock<String>=std::sync::OnceLock::new();
        NAME.get_or_init(||{
            let n=game_space_meter(2,0,&mut []).unwrap().bytes;
            let mut v=vec![0;n as usize];
            assert!(game_space_meter(2,0,&mut v).unwrap().ok);
            String::from_utf8(v).unwrap()
        })
    }
    fn checkpoint(&self)->Box<dyn Any>{assert_eq!(request(3).action,3);Box::new(())}
    fn restore(&mut self,_:&dyn Any){assert_eq!(request(4).action,0);}
    fn save(&self,_:&mut data::Writer){assert_eq!(request(5).bytes,0);}
    fn load(&mut self,_:&mut data::Reader)->Result<(),data::DecodeError>{assert_eq!(request(6).action,0);Ok(())}
    fn checkpoint_cost(&self)->Cost{Cost::Bytes(request(7).bytes.into())}
    fn as_any(&self)->&dyn Any{assert_eq!(request(8).action,4);self}
    fn as_any_mut(&mut self)->&mut dyn Any{assert_eq!(request(9).action,4);self}
}
pub fn register<G:Grid>(r:Registration)->Registration{
    assert_eq!(request(0).action,1);
    let r=spatial::register::<G>(r);
    assert_eq!(request(1).action,2);
    r.capability(None,|key|Box::new(Meter([key])))
}
fn dispatch(w:&World,op:u32)->Option<spatial::Work>{
    let r=request(op);
    let key=&w.capability::<Meter>().0[r.slot as usize];
    match r.action{
        5=>Some(spatial::work(w,key)),
        6=>{spatial::reset_work(w,key);None}
        _=>unreachable!(),
    }
}
pub fn work(w:&World)->spatial::Work{dispatch(w,10).unwrap()}
pub fn reset_work(w:&World){assert!(dispatch(w,11).is_none());}
