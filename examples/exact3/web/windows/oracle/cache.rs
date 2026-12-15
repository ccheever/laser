// Run the exact private ancestor visitors from the pinned source against
// a generated plan with one region per arm. The only stubs expose rows.
include!(env!("BINDINGS"));
include!(env!("COLD_METHOD"));
use ffi::*;
use std::collections::BTreeSet;
#[derive(Clone,Copy)]
struct NodesId(u32);
mod exact_plan {
    #[derive(Clone,Copy)]
    pub struct ArmsId(pub u32);
}
#[derive(PartialEq)]
enum RegionKind { Each, Other }
enum NodeType { List, ScrollView }
impl NodeType {
    fn from_wire(kind:u8)->Option<Self>{
        match kind {4=>Some(Self::List),3=>Some(Self::ScrollView),_=>None}
    }
}
struct NodesRow{parent:Option<NodesId>,arm:Option<exact_plan::ArmsId>,node_type:u8}
struct Region{parent:Option<NodesId>,arm:Option<exact_plan::ArmsId>,kind:RegionKind}
struct Arm{region:usize}
struct Plan{nodes:Vec<NodesRow>,regions:Vec<Region>,accepted:BTreeSet<u32>}
impl Plan {
    fn node(&self,id:NodesId)->&NodesRow{&self.nodes[id.0 as usize]}
    fn arm(&self,id:exact_plan::ArmsId)->Arm{Arm{region:id.0 as usize}}
    fn region(&self,id:usize)->&Region{&self.regions[id]}
}
fn pitch(plan:&Plan,id:NodesId)->Option<()>{plan.accepted.contains(&id.0).then_some(())}
include!(env!("ANCESTORS"));

include!("group_table.rs");
fn main() {
    let mut seed=0x71043381u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let floats=[0.0,-0.0,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,
                f64::from_bits(1),-f64::from_bits(1),-1.,1.,32.,960.,f64::MAX];
    let mut trials=0;
    for pitch in floats {
        for port in floats {
            for present in [true,false] {
                for n in [0,1,2,31,32,33,u32::MAX] {
                    let w=Window{pitch,port:present.then_some(port)};
                    assert_eq!(w.cold_count(n as usize),web_window_visible(pitch,port,present,n).unwrap() as usize,
                               "pitch {pitch:?}, port {port:?}, present {present}, n {n}");
                    trials+=1;
                }
            }
        }
    }
    let mut comparisons=0;
    let mut probes=0;
    for _ in 0..128 {
        let mut plan=Plan{nodes:vec![],regions:vec![],accepted:BTreeSet::new()};
        let mut nodes=Vec::new();
        let mut arms=Vec::new();
        let mut table=[WebWindowsEntry::default();128];
        let mut count=0;
        for i in 0..128u32 {
            let mut parent=None;
            let mut arm=None;
            if i>0 {
                match next()>>28 {
                    0=>(),
                    1..=5=>arm=Some(exact_plan::ArmsId(next()%i)),
                    _=>parent=Some(NodesId(next()%i)),
                }
            }
            let kind=(next()>>24)%6;
            let rk=(next()>>24)%4;
            let link=WebWindowsLink{parent:parent.map_or(u32::MAX,|p|p.0),arm:arm.map_or(u32::MAX,|a|a.0),kind};
            nodes.push(link);
            arms.push(WebWindowsLink{kind:rk,..link});
            plan.nodes.push(NodesRow{parent,arm,node_type:kind as u8});
            plan.regions.push(Region{parent,arm,kind:if rk==2{RegionKind::Each}else{RegionKind::Other}});
            if kind==4 && next()>>31!=0 {
                plan.accepted.insert(i);
                let val=WebWindowsEntry{site:i,pitch:floats[(i as usize)%floats.len()].to_bits(),..Default::default()};
                assert!(web_window_store(&mut table,count,&val).unwrap());
                assert_eq!(table[count as usize],val);
                count+=1;
            }
        }
        let rows=&table[..count as usize];
        for (i,n) in plan.nodes.iter().enumerate(){
            assert_eq!(plan.accepted.contains(&(i as u32)),web_window_find(rows,i as u32).unwrap()!=0);
            probes+=1;
            for mode in 0..4{
                let v=nodes[i];
                let expected=if mode==3{has_enclosing_repeat(&plan,n)}else{contains(&plan,n.parent,n.arm,mode>=1,mode>=2)};
                assert_eq!(web_window_chain(&nodes,&arms,rows,v.parent,v.arm,mode,&mut []).unwrap(),i64::from(expected));
                comparisons+=1;
            }
        }
    }
    let (ranges,subsets,interned)=grouped_tables();
    println!("{trials} {probes} {comparisons} {ranges} {subsets} {interned}");
}
