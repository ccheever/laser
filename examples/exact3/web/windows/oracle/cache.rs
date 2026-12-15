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
    let (sorts,checks)=height_tables();
    println!("{trials} {probes} {comparisons} {ranges} {subsets} {interned} {sorts} {checks}");
}

fn height_tables()->(usize,usize) {
    let mut seed=1337u32;
    let mut sorts=0;
    let pool=["", "a", "á", "🚀", "height", "he", "height 0s", "b","z","a\0","ab","é","🙂"];
    for n in 0..4096 {
        let words:Vec<_>=(0..n%49).map(|_|{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            pool[seed as usize % pool.len()]
        }).collect();
        let mut text=Vec::new();
        let spans:Vec<_>=words.iter().map(|s|{
            let span=WebWindowsWord{start:text.len() as u32,size:s.len() as u32};
            text.extend_from_slice(s.as_bytes());
            span
        }).collect();
        let mut ranks=vec![0;words.len()];
        let mut order=vec![0;words.len()];
        let unique=web_height_words(&text,&spans,&mut order,&mut ranks).unwrap();
        let expected:Vec<_>=words.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
        assert_eq!(unique as usize,expected.len());
        for (i,&s) in expected.iter().enumerate() {
            assert_eq!(order[i] as usize,words.iter().position(|w| *w==s).unwrap());
        }
        for (&s,&rank) in words.iter().zip(&ranks) {
            assert_eq!(s,expected[rank as usize-1]);
        }
        sorts+=1;
    }
    let mut checks=0;
    let mut targets=[WebWindowsTarget::default();3];
    for (i,(first,end)) in [(0,1),(1,3),(3,5)].into_iter().enumerate() {
        assert!(web_height_target(&mut targets,i as u32+1,i as u32,first,end).unwrap());
    }
    let spans:Vec<_>=(0..5).map(|i|WebWindowsWord{start:i*13,size:13}).collect();
    let edge=[0.,-0.,1.,-3.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-f64::from_bits(1)];
    for j in 0..13 {
        for a in edge {
            let mut rows=[[0.;13];5];
            for (row,x) in rows.iter_mut().zip([1.,f64::NAN,a,-0.,1.]) { row[j]=x; }
            for b in edge {
                let mut value=[0.;13];
                value[j]=b;
                let expected=rows[1..].iter().position(|v|v==&value).map_or(0,|i|i as i64+1);
                assert_eq!(web_height_find_choice(&targets,rows.as_flattened(),&spans,&value).unwrap(),expected);
                assert_eq!(web_height_match(rows.as_flattened(),&spans[1..],&value).unwrap(),expected);
                checks+=1;
            }
        }
    }
    (sorts,checks)
}
