#[derive(Clone,Copy)]
struct Code{op:Opcode,args:[u64;1]}
struct Derive{owner:Option<u32>,unsettled:bool}
struct Plan{derives:Vec<Derive>}
struct Cold<'a>{known_slots:Vec<bool>,plan:&'a Plan}
mod active {
    pub(super) fn walk(_: &super::Plan, data:Vec<super::Code>)->Vec<super::Code>{data}
}
impl Cold<'_> {
/*PURE*/
}
enum RegionKind {Other, When, Match}
struct Region {kind:RegionKind}
enum Value {Unit, Bool(bool), Option(Option<u8>)}
#[derive(PartialEq)]
struct SlotsId(u32);
struct Slot{owner:Option<u32>,persist:bool}
struct Facts{route_arms:Option<()>}
struct Document{facts:Facts,router:Option<SlotsId>,resources:Vec<()>}
fn initial(plan:Document,s:Slot)->Option<bool> {
    /*START*/
    for i in 0..1 {
        /*ELIGIBLE*/
        return Some(true)
    }
    None
}
fn main(){
    for mask in 0..32u8 {
        let plan=Document{facts:Facts{route_arms:(mask&1!=0).then_some(())},
            router:(mask&4!=0).then_some(SlotsId(0)),resources:vec![();((mask>>1)&1) as usize]};
        let s=Slot{owner:(mask&8!=0).then_some(1),persist:mask&16!=0};
        println!("initial {} {} {} {} {} {}",mask&1,mask>>1&1,mask>>2&1,mask>>3&1,mask>>4,initial(plan,s).is_some());
    }
    for op in Opcode::ALL {
        for arg in 0..=if op==Opcode::Call {255} else {0} {
            let ins=Code{op,args:[arg]};
            let ops=[ins];
            let init=!(/*INIT*/);
            println!("pure {} {arg} 0 1 {init}",op as u8);
            for flags in 0..if op==Opcode::LoadSlot||op==Opcode::LoadDerive {16} else {1} {
                let mut plan=Plan{derives:vec![]};
                if flags&2!=0 {plan.derives.push(Derive{owner:(flags&4!=0).then_some(1),unsettled:flags&8!=0});}
                let cold=Cold{plan:&plan,known_slots:vec![flags&1!=0]};
                println!("pure {} {arg} {flags} 0 {}",op as u8,cold.pure_s0(ins));
            }
        }
        for (a,b) in [(op,Opcode::Return),(Opcode::Str,op)] {
            for extra in 0..2 {
                println!("literal {} {} {extra} {}",a as u8,b as u8,a==Opcode::Str&&b==Opcode::Return&&extra==0);
            }
        }
    }
    for k in 0..3 {
        for v in 0..5 {
            for arm_idx in 0..3 {
                let region=Region{kind:match k {1=>RegionKind::When,2=>RegionKind::Match,_=>RegionKind::Other}};
                let val=match v{1=>Value::Bool(false),2=>Value::Bool(true),3=>Value::Option(None),4=>Value::Option(Some(0)),_=>Value::Unit};
                let want=/*UNMATCHED*/;
                println!("unmatched {k} {v} {arm_idx} {want}");
            }
        }
    }
}
