use crate::pinned_plan as exact_plan;
use exact_plan::{Code,Opcode};
use std::collections::BTreeSet;
#[derive(Copy,Clone)]
struct Id(u32);
struct Range { start:u32, len:u32 }
impl Range {
    fn iter(&self)->impl Iterator<Item=Id> { (self.start..self.start+self.len).map(Id) }
}
struct Node { parent:Option<Id>,arm:Option<Id>,bindings:Range,handlers:Range }
struct Region { parent:Option<Id>,arm:Option<Id>,arms:Range,subject:Code,key:Code }
struct Binding { expr:Code }
struct Derive { body:Code }
struct Plan {
    code:Vec<u8>, derives:Vec<Derive>, resources:Vec<Vec<Code>>, nodes:Vec<Node>,
    bindings:Vec<Binding>, regions:Vec<Region>, string:String, guards:Vec<u32>
}
impl Plan {
    fn code(&self,c:Code)->&[u8]{&self.code[c.offset as usize..(c.offset+c.len) as usize]}
    fn region(&self,i:exact_plan::RegionsId)->&Region{&self.regions[i.0 as usize]}
    fn node(&self,i:exact_plan::NodesId)->&Node{&self.nodes[i.0 as usize]}
    fn binding(&self,i:Id)->&Binding{&self.bindings[i.0 as usize]}
    fn str(&self,i:exact_plan::StrId)->&str{assert_eq!(i.0,0);&self.string}
}
mod regions{pub(super) fn route_guard_regions(p:&super::Plan)->Vec<u32>{p.guards.clone()}}
fn range(start:u32,len:u32)->Range{Range{start,len}}
fn span(offset:u32,len:u32)->Code{Code{offset,len}}
pub fn cases(){
    for i in 0..32u32 {
        let mut pool=vec![7,0,0,0,0,7,0,0,0,0,2,0,0,0,0,8,0,0,0,0,40];
        if i&4!=0 { pool[10]=7; } // cycle is visited once
        let empty=span(0,0);
        let root=span(0,10);
        let mut plan=Plan{
            code:pool,derives:vec![Derive{body:span(10,10)}], resources:vec![vec![span(20,1)]],
            string:"x".repeat((589+i%4) as usize),
            nodes:vec![Node{arm:None,parent:Some(Id(1)),bindings:range(0,1),handlers:range(0,0)},
                       Node{arm:Some(Id(2)),parent:None,bindings:range(0,0),handlers:range(0,0)},
                       Node{arm:Some(Id(1)),parent:None,bindings:range(0,0),handlers:range(0,80)}],
            bindings:vec![Binding{expr:root}],
            regions:(0..3).map(|r|Region{arm:(r==2).then_some(Id(0)),parent:None,
                arms:range(r,1),subject:empty,key:empty}).collect(),guards:vec![0,1]};
        if i&8!=0 {plan.nodes[0].handlers.len=75+(i%3);}
        if i&16!=0 {plan.regions[2].key=root;}
        let id=|v:Option<Id>|v.map_or(0,|x|x.0+1);
        let nodes:Vec<_>=plan.nodes.iter().flat_map(|n|[id(n.parent),id(n.arm),n.bindings.start,n.bindings.len,n.handlers.len]).collect();
        let regions:Vec<_>=plan.regions.iter().flat_map(|r|[id(r.parent),id(r.arm),r.arms.start,r.arms.len,r.subject.offset,r.subject.len,r.key.offset,r.key.len]).collect();
        let answer=worth_splitting(&plan);
        println!("{}",serde_json::json!([[plan.code,3,plan.guards,nodes,regions,[0,10],[10,10],[20,1],[1],[plan.string.len()]],answer]));
    }
}
pub fn compare(){
    let mut p=Plan{code:Vec::new(),derives:vec![Derive{body:span(0,0)}],resources:vec![vec![span(0,0)]],
        nodes:vec![],regions:vec![],bindings:vec![],guards:vec![],string:String::new()};
    let mut state=0x245cab35u32;
    let mut active_count=0;
    let mut session_count=0;
    let mut got=[0;128];
    let mut dst=[0;256];
    for i in 0..1_000_000 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        p.code.clear();
        for n in 0..3 {
            let start=p.code.len() as u32;
            let token=(state>>(n*6))&63;
            if token&1!=0 {p.code.extend([7,0,0,0,0])}
            if token&2!=0 {p.code.extend([8,0,0,0,0])}
            p.code.extend([1,(token>>2) as u8,40]);
            let c=span(start,p.code.len() as u32-start);
            if n==0 {p.derives[0].body=c}
            if n==1 {p.resources[0][0]=c}
            if n==2 {
                let d=p.derives[0].body;let r=p.resources[0][0];
                let size=crate::k::web_transaction_active(&p.code,c.offset,c.len,&[d.offset,d.len],&[r.offset,r.len],&[1],&mut got).unwrap();
                let expected:Vec<_>=active::walk(&p,vec![c]).into_iter().flat_map(|op|[op.op as u64,op.args[0]]).collect();
                assert_eq!(size*2,expected.len() as i64,"trial {i} {:?}",p.code);
                assert_eq!(&got[..expected.len()],&expected,"trial {i} {:?}",p.code);
                active_count+=1;
            }
        }
        let field=format!("v{state}");
        let bound=BTreeSet::from([field.clone(),String::from("nav")]);
        let mut written=BTreeSet::new();
        if state&1!=0{written.insert(field.clone());}
        let name="nav".to_owned()+&field+&field+"nav";
        let size=field.len() as u32;
        let mut positions=vec![0,3,3,size];
        if state&1!=0{positions.extend([3+size,size]);}
        let count=positions.len() as u32/2;
        let mut ends=vec![2,count];
        let mut common=bound;
        if state&2!=0 {
            positions.extend([3+size*2,3]);ends.extend([count+1,count+1]);
            common=common.intersection(&BTreeSet::from([String::from("nav")])).cloned().collect();
        }
        if state&4!=0{written.insert(String::from("nav"));}
        let text=build_canonical_session(&common,&written);
        let len=crate::k::web_transaction_session(name.as_bytes(),&positions,&ends,state&4!=0,&mut dst).unwrap();
        assert_eq!(len,text.len() as i64,"{state}");
        assert_eq!(&dst[..text.len()],text.as_bytes(),"{state}");
        session_count+=1;
    }
    println!("{}",serde_json::json!({"active":active_count,"session":session_count}));
}
