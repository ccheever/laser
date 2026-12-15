use crate::pinned_plan as exact_plan;
use exact_plan::Code;
pub(super) struct Action{pub body:Code}
pub(super) struct Slot{init:Code}
pub(super) struct Timer{gate:Code,action:usize}
pub(super) struct Plan{
    pub derives:Vec<Action>,pub resources:Vec<Vec<Code>>,bytes:Vec<u8>,
    actions:Vec<Action>,timers:Vec<Timer>,slots:Vec<Slot>
}
impl Plan{
    pub fn code(&self,c:Code)->&[u8]{&self.bytes[c.offset as usize..(c.offset+c.len) as usize]}
    fn action(&self,i:usize)->&Action{&self.actions[i]}
}
pub fn compare(){
    let span=|offset,len| Code{offset,len};
    let mut plan=Plan{
        bytes:vec![6,0,0,0,0,40,1,0,40,7,0,0,0,0,33,0,8,0,0,0,0,40,1,1,40],
        actions:vec![Action{body:span(9,5)},Action{body:span(16,5)},Action{body:span(21,1)}],
        slots:vec![Slot{init:span(6,3)},Slot{init:span(22,3)}],timers:Vec::new(),
        derives:vec![Action{body:span(14,2)}],resources:vec![vec![span(9,5)]]
    };
    let mut seed=1740197u32;
    let mut accepted=0;
    let mut checked=0;
    let mut timers=Vec::new();
    for i in 0..1_000_000{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        plan.timers.clear();
        timers.clear();
        plan.bytes[1]=match seed%7{0=>1,1=>2,_=>0};
        plan.bytes[7]=u8::from(seed%5==0);
        plan.bytes[15]=if seed&1==0 {0}else{(seed%62) as u8};
        let len=match seed%11{0=>2,1=>4,_=>3};
        plan.slots[0].init=span(6,len);
        for j in 0..(seed>>10)%5{
            let action=((seed>>j)%3) as usize;
            let c=plan.actions[action].body;
            let size=match (seed>>j)%13{0=>5,1=>8,2=>1,_=>6};
            timers.extend([c.offset,c.len,0,size]);
            plan.timers.push(Timer{gate:span(0,size),action});
        }
        let want=all_timers_cold_off(&plan);
        let got=crate::k::web_transaction_timers_off(&plan.bytes,&timers,&[6,len,22,3],&[14,2],&[9,5],&[1]).unwrap();
        assert_eq!(want,got,"timer case {i}");
        accepted+=u32::from(got);
        checked+=1;
    }
    println!("{}",serde_json::json!({"timers":checked,"off":accepted}));
}
