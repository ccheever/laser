use std::cell::Cell;

struct Plan { flags:u64, events:Cell<u64> }
impl Plan {
    fn str(&self,_:u32)->&str { self.record(2); "é" }
    fn record(&self,x:u64){self.events.set(self.events.get()*10+x);}
}
struct SlotsId(u32);
struct Row { name:u32, ty:u32 }
#[derive(Clone)]
struct Value(u64);
impl Value {
    fn conforms(&self,p:&Plan,_:u32)->bool{
        p.record(5);
        p.flags&16!=0
    }
}
mod terminal_reload {
    use super::*;
    pub(super) fn is_carryable_root_slot(p:&Plan,id:SlotsId)->bool {
        assert_eq!(id.0,41);
        p.record(1);
        p.flags&4!=0
    }
    pub(super) fn types_compatible(_: &(),ty:u32,p:&Plan,_:u32)->bool{
        p.record(30+u64::from(ty));
        p.flags&8!=0
    }
}
struct Carry { old_plan:(), root_slots:Vec<(String,u32,Value)> }
#[derive(Default)]
struct Report { carried_slots:Vec<String>,reset_slots:Vec<String> }
struct Seed { carry:Carry,boot_inits:Vec<Option<Value>>,report:Report }
include!("original_carry_slot.rs");

pub fn cases(){
    for flags in 0u64..32{
        let label=format!("carry_slot_{}",flags/4);
        for n in 0..=3{
            for matches in 0u64..(1<<n) {
                let root_slots=(0..n).map(|i|{
                    let name=if matches&(1<<i)!=0{"é"}else{["e","ê","éx"][i]};
                    (name.to_owned(),i as u32,Value(11+i as u64))
                }).collect();
                let mut seed=Seed{carry:Carry{old_plan:(),root_slots},boot_inits:vec![],report:Report::default()};
                let p=Plan{flags,events:Cell::new(0)};
                let loan=(flags&2!=0).then_some(&mut seed);
                let value=if flags&1!=0 {original::<true>(&p,loan)}else{original::<false>(&p,loan)};
                let kind=match seed.boot_inits.as_slice(){[]=>0,[None]=>1,[Some(Value(7))]=>2,_=>panic!()};
                let report=match (seed.report.carried_slots.as_slice(),seed.report.reset_slots.as_slice()){
                    ([],[])=>0,([s],[]) if s=="é"=>1,([],[s]) if s=="é"=>2,_=>panic!()
                };
                super::record(&label,195,"",&[],&[flags,n as u64,matches],0,&[value.0,kind,report,p.events.get()]);
            }
        }
    }
}
