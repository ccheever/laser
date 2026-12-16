use exact_plan::Value;
use std::cell::Cell;
type Command=(String,Vec<Value>);
struct State { routes:Option<Routes> }
struct Routes { history:Cell<u64> }
struct Font { reject:bool, forward:bool, calls:Cell<u64> }
enum ActionError { RouterRefused }
enum CoreFault { InvalidPlan }
fn refuse(_:ActionError,_:CoreFault)->u64 { 2 }
impl Font {
    fn stage(&self,_:(),commands:&mut Vec<Command>,_:&mut ())->Result<Option<u64>,u64> {
        self.calls.set(self.calls.get()+1);
        if self.reject {return Err(1);}
        if !self.forward { commands.retain(|(name,_)| name!="font"); }
        Ok(Some(9))
    }
}
impl Routes {
    fn canonical_url(&self,raw:&str)->Result<String,()> {
        self.history.set(self.history.get()*10+if raw=="bad"{2}else{1});
        if raw=="bad"{Err(())}else{Ok("/canon".into())}
    }
}
include!("original_precommit.rs");
pub fn cases() {
    for flags in 0u64..32 {
        for a in 0..6 {
            for b in 0..6 {
                let font=(flags&2!=0).then(||Box::new(Font{
                    calls:Cell::new(0),reject:flags&4!=0,forward:flags&8!=0,
                }));
                let state=State { routes:(flags&16!=0).then(||Routes{history:Cell::new(0)}) };
                let input=[a,1,b,2];
                let mut commands=input.map(|v|match v {
                    0=>("other".to_string(),vec![]),
                    1=>("font".to_string(),vec![]),
                    2=>("openWindow".to_string(),vec![Value::str("ok")]),
                    3=>("openWindow".to_string(),vec![Value::str("bad")]),
                    4=>("openWindow".to_string(),vec![]),
                    _=>("openWindow".to_string(),vec![Value::Number(1.)]),
                }).to_vec();
                let mut seen=0;
                let result=if flags&1!=0 { original::<{crate::ROOT_FONT}>(&state,&font,&mut commands,&mut seen) }
                    else { original::<0>(&state,&font,&mut commands,&mut seen) };
                let mut expected=vec![result.err().unwrap_or(0),font.as_ref().map_or(0,|f|f.calls.get()),seen,
                    state.routes.map_or(0,|r|r.history.get()),commands.len() as u64];
                for (name,args) in commands {
                    expected.push(match name.as_str(){
                        "other"=>0,"font"=>1,_=>match args.first(){
                            None=>4, Some(v)=>match v.as_str(){Some("ok")=>2,Some("bad")=>3,Some("/canon")=>6,_=>5}
                        },
                    });
                }
                super::record(&format!("precommit_{}",flags/4),191,"",&input,&[flags],0,&expected);
            }
        }
    }
}
