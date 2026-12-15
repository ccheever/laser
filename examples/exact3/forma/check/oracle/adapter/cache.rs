use crate::{Design, Diagnostic, Folding, Vocab};
use std::sync::Mutex;
type Answer=Result<Folding,Vec<Diagnostic>>;
struct Slots {
    control:[u32;9],
    keys:[Vec<u8>;4],
    results:[Option<Answer>;4],
}
impl Slots {
    fn request(&mut self,key:&[u8],trace:u32,op:u32)->usize{
        let [a,b,c,d]=&self.keys;
        laser_forma::forma_cached(key,a,b,c,d,trace,op,&mut self.control).unwrap() as usize
    }
}
static STORE:Mutex<Slots>=Mutex::new(Slots{
    control:[0;9],keys:[const{Vec::new()};4],results:[const{None};4],
});
pub(crate) fn cached(design:Design,vocab:&Vocab,check:fn(Design,&Vocab)->Answer)->Answer{
    let trace=crate::trace::on() as u32;
    let key=crate::check_wire::design(&design,vocab);
    if let Ok(mut slots)=STORE.lock(){
        match slots.request(&key,trace,if cfg!(test){2}else{0}){
            5=>{drop(slots);return check(design,vocab)}
            4=>{}
            hit=>return slots.results[hit].as_ref().unwrap().clone(),
        }
    }
    let answer=check(design,vocab);
    if let Ok(mut slots)=STORE.lock(){
        let i=slots.request(&key,trace,1);
        slots.keys[i]=key;slots.results[i]=Some(answer.clone());
    }
    answer
}
