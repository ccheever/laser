use exact_core_regions::template::{address, occurrences};

fn lit(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        s.push_str(&format!("\\x{b:02x}"));
    }
    s.push('"');
    s
}

fn path_case(path: &str, key: &str) {
    let answer = address(path, key);
    let (path, key, want) = (lit(path.as_bytes()), lit(key.as_bytes()), lit(answer.as_bytes()));
    println!("\tif not cr_check_address(path: {path}, key: {key}, want: {want}): return false");
    parse_case(&answer);
}

fn parse_case(s: &str) {
    let mut at = 0;
    for key in occurrences(s) {
        let start = key.as_ptr() as usize - s.as_ptr() as usize;
        let end = start + key.len();
        let span = ((start as u64) << 32) | end as u64;
        println!("\tif cr_next(data: {}, start: {at})!={span}: return false", lit(s.as_bytes()));
        at = end;
    }
    println!("\tif cr_next(data: {}, start: {at})!=0: return false", lit(s.as_bytes()));
}

fn main() {
    delivered();
    components();
    events();
    println!("pub fn test_cr_template() -> bool:");
    for (path,key) in [("", ""), ("/0","n:1"), ("/0:3:n:7/1","s:a key of more than nine bytes"),("/1:0:/99","s:海/🌲:")] {
        path_case(path, key);
    }
    for n in [0, 9, 10, 99, 100, 12_345, usize::MAX] {
        println!("\tif not cr_check_digits(n: {n}, want: b\"{n}\"): return false");
    }
    for s in ["/", "/:1:x",":+1:z",":01:z",":1:é",":33:",":4294967296:x",":1:a/:2:bc",":0::0:"] {
        parse_case(s);
    }
    let mut x = 817_u32;
    for _ in 0..16 {
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        path_case(&format!("/{x}"), &"x".repeat((x%31) as usize));
    }
    println!("\treturn true");
}

use exact_core_regions::template::delivered::{own, resource};
use exact_plan::{Opcode, Operand, Stdlib};
include!("harvest/body.rs");

fn wire(code: &[u8]) {
    let src = lit(code);
    let value = resource(code).map_or(0, |n| n as u64 + 1);
    println!("\tif cr_own(body: {src}, index: true)!={}: return false", own(code));
    println!("\tif cr_resource({src})!={value}: return false");
}

fn delivered() {
    println!("pub fn test_cr_opcodes() -> bool:");
    for op in Opcode::ALL {
        if op!=Opcode::Call {wire(&body(op,0));}
    }
    wire(&[Opcode::LoadItem as u8]);
    for op in [Opcode::LoadItem, Opcode::LoadIndex] {
        let mut outer=body(op,0);
        outer[1]=1;
        wire(&outer);
    }
    println!("\treturn true\npub fn test_cr_roster() -> bool:");
    for id in 0..Stdlib::ALL.len() {
        wire(&body(Opcode::Call,id as u8));
    }
    for id in [0, 1, 0x8000007f, u32::MAX] {
        let mut buf=body(Opcode::LoadResource,0);
        buf[1..5].copy_from_slice(&id.to_le_bytes());
        for i in 0..=buf.len() {wire(&buf[..i]);}
    }
    println!("\treturn true\npub fn test_cr_random() -> bool:");
    let mut x=782_u64;
    for i in 0..64 {
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut buf=body(Opcode::Call,x as u8);
        buf.extend_from_slice(&x.to_le_bytes()[..i%9]);
        wire(&buf);
    }
    println!("\treturn true");
}

include!("harvest/projection.rs");

fn array(name:&str, xs:&[u32]) -> String {
    println!("\tvar {name}: FixedArray[u32, {}]=fixed_new()", xs.len().max(1));
    for (j,x) in xs.iter().enumerate() {
        if *x!=0 {println!("\t{name}[{j}]={x}");}
    }
    println!("\tlet {name}_all={name}.as_slice()");
    println!("\tlet {name}_view={name}_all.take({})",xs.len());
    format!("{name}_view")
}

fn components(){
    use exact_plan::*;
    use exact_core_regions::template::{component_scopes, component_fills};
    for n in 0..8 {
        let mut p=Plan::default();
        for i in 0..6 {
            p.regions.push(RegionsRow{parent:None,arm:if i==5 {Some(ArmsId(4))}else{None},order:i,kind:RegionKind::When,subject:Code::default(),key:Code::default(),arms:ArmsRange{start:i,len:1}});
            p.arms.push(ArmsRow{region:RegionsId(i)});
        }
        for i in 0..3 {
            p.component_defs.push(ComponentDefsRow{name:StrId(i),arm:ArmsId(i),props:Default::default()});
            p.component_uses.push(ComponentUsesRow{def:ComponentDefsId(i),parent:None,arm:i.checked_sub(1).map(ArmsId),order:i,args:Default::default()});
        }
        p.component_def_frames.push(ComponentDefFramesRow{def:ComponentDefsId(2),slots:Default::default(),action_props:Default::default()});
        for (id,fill) in [(0,3),(1,4),(1,3)] {
            p.component_use_frames.push(ComponentUseFramesRow{use_id:ComponentUsesId(id),action_args:Default::default(),slot_arm:Some(ArmsId(fill))});
        }
        for (bit,def,arm) in [(1,0,5),(2,1,1),(4,0,0)] {
            if n&bit!=0 {p.component_slots.push(ComponentSlotsRow{def:ComponentDefsId(def),arm:Some(ArmsId(arm)),parent:None,order:0});}
        }
        println!("pub fn test_cr_scopes_{n}() -> bool:");
        for (i,table) in cr_tables(&p).iter().enumerate(){ array(&format!("c{i}"),table); }
        println!("\tvar rows: FixedArray[u32, 3]=fixed_new()\n\tvar work: FixedArray[u32, 15]=fixed_new()");
        println!("\tif not cr_component_scopes(defs: c0_view, parents: c1_view, uses: c2_view, frames: c3_view, captured: c4_view, slots: c5_view, edit rows: rows.as_mut_slice(), edit work: work.as_mut_slice()): return false");
        for (i,s) in component_scopes(&p).iter().enumerate(){
            let tag=s.slot_arm.map_or(u32::from(s.captured),|a|a.0+2);
            println!("\tif rows[{i}]!={tag}: return false");
        }
        let mut at=0;
        for (u,a) in component_fills(&p){
            let pair=(u.order as u64)<<32 | (a.0 as u64+2);
            println!("\tif cr_component_fills(rows: rows.as_slice(), start: {at})!={pair}: return false");
            at=u.order+1;
        }
        println!("\treturn cr_component_fills(rows: rows.as_slice(), start: {at})==0");
    }
}
struct Scope;
impl exact_core_eval::Scope for Scope {
    fn slot(&mut self,_:exact_plan::SlotsId,pc:usize)->Result<exact_plan::Value,exact_core_eval::Trap>{Err(exact_core_eval::Trap::Malformed{pc})}
    fn executable(&self,_:u32)->Option<std::rc::Rc<[exact_core_eval::Step]>>{None}
    fn cut(&self,_:Option<u32>)->Option<u16>{None}
}

fn events(){
    use exact_core::SlotId;
    use exact_core_regions::mounted::{Sites,EventError};
    use exact_plan::*;
    let mut p=Plan::default();
    let mut sites=Sites::default();
    let kinds=[EventKind::Press,EventKind::Navigate,EventKind::Drop,EventKind::Dragenter,EventKind::Dragover,EventKind::Dragleave,EventKind::Keyboardgeometrychange,EventKind::Press];
    p.nodes.to_mut().push(NodesRow{node_type:0,arm:None,parent:None,order:0,bindings:Default::default(),handlers:HandlersRange{start:0,len:kinds.len() as u32},surface:None});
    for (i,event) in kinds.into_iter().enumerate(){
        p.handlers.push(HandlersRow{event,action:ActionsId(i as u32),args:Default::default()});
        p.actions.push(ActionsRow{name:StrId(0),params:Default::default(),writes:Default::default(),body:Default::default()});
    }
    let events=lit(&kinds.map(|k|k as u8));
    let id=SlotId::initial(7);
    println!("pub fn test_cr_events() -> bool:");
    for target in [None,Some(NodesId(0)),Some(NodesId(4))] {
        for kind in [EventKind::Press,EventKind::Drop,EventKind::Change] {
            let tag=match sites.handler(&p,id,target,kind){
                Ok(h)=>2+h.action.0,Err(EventError::UnknownTarget(_))=>0,
                Err(EventError::MissingHandler(_))=>1,_=>unreachable!()
            };
            let row=target.map_or(u32::MAX,|t|t.0);
            println!("\tif cr_handler(row: {row}, nodes: 1, first: 0, kind: {}, events: {events})!={tag}: return false",kind as u32);
        }
    }
    println!("\tvar rows: FixedArray[u64, 6]=fixed_new()");
    let mut count=0;
    for (slot,s) in [(10,""),(1,"ordinary"),(7,"CHECKBOX"),(7,"rADio"),(7,"File"),(7,"date"),(7,"time"),(7,"DaTetime-local"),(7,"daté"),(7,"radio ")] {
        let target=SlotId::initial(slot);
        let text=lit(s.as_bytes());
        let control=StrId(p.strings.len() as u32);
        p.strings.push(s);
        sites.mount(&p,target,NodesId(0),Some(control)).unwrap();
        let result=sites.invocation(&p,target,None,EventKind::Press,Some(Value::Bool(true)),&mut Scope,None);
        let rejected=matches!(result,Err(EventError::ControlPayload(_)));
        let code=if rejected {control.0} else {u32::MAX};
        let tag=if rejected {2}else{4};
        let prev=count;
        count=(count+2).min(6);
        println!("\tif cr_sites_mount(edit rows: rows.as_mut_slice(), count: {prev}, slot: {slot}, gen: 0, node: 0, control: {}, text: {text})!={count}: return false",control.0);
        let node=sites.node(target).unwrap().0;
        println!("\tif not cr_check_site(rows: rows.as_slice(), count: {count}, slot: {slot}, want: {}): return false",((code as u64)<<32)|node as u64);
        println!("\tif cr_invocation(kind: 0, cursor: 0, args: 0, takes: 0, payload: true, control: {rejected}, named: false, evaluator: false)!={tag}: return false");
    }
    for kind in kinds {
        for takes in 0..2 {
            for a in &mut p.actions { a.params.len=takes; }
            let (_,params)=sites.invocation(&p,id,None,kind,Some(Value::Bool(true)),&mut Scope,Some(|_,_,_|unreachable!())).unwrap();
            println!("\tif cr_invocation(kind: {}, cursor: 0, args: 0, takes: {takes}, payload: true, control: false, named: false, evaluator: true)!={}: return false",kind as u32,params.len());
        }
    }
    println!("\treturn true");
}
