// The scratch driver inserts the original ancestor walk and the declared
// split CSS block verbatim. Project only the fields read by these blocks.
mod exact_plan {
    #[derive(Clone,Copy,PartialEq)]
    pub enum RegionKind {Each,When}
}
use exact_plan::RegionKind;
struct Region {kind:RegionKind,arm:Option<usize>}
struct Arm {region:usize}
struct Slot {owner:Option<usize>}
struct DefFrame {def:usize}
struct Def {arm:usize}
struct Kept(Vec<Option<usize>>);
impl Kept {fn kept_depth(&self,i:usize)->Option<usize>{self.0[i]}}
#[derive(PartialEq,Clone,Copy)]
struct RouteId(u32);
struct Route {parent:Option<RouteId>}
struct Split {route:RouteId,width:u32,min_width:u32,min_pane:u32,max_pane:u32}
#[derive(Default)]
struct Plan {regions:Vec<Region>,routes:Vec<Route>,route_splits:Vec<Split>,slots:Vec<Slot>,component_def_frames:Vec<DefFrame>}
impl Plan {
    fn arm(&self,region:usize)->Arm {Arm{region}}
    fn region(&self,i:usize)->&Region {&self.regions[i]}
    fn component_def(&self,def:usize)->Def {Def{arm:def}}
}
include!(env!("BOUNDARIES"));
fn boundaries(){
    for flags in [vec![true],vec![false],vec![true,true],vec![true,false],vec![false,true],vec![true;129]] {
        let mut plan=Plan::default();
        let mut words=vec![flags.len() as u32,0];
        for (i,each) in flags.iter().copied().enumerate(){
            plan.regions.push(Region{kind:if each{RegionKind::Each}else{RegionKind::When},arm:i.checked_sub(1)});
            words.extend([i as u32,each as u32,0]);
        }
        words.extend([flags.len() as u32,0]);
        let depth=ancestor(&plan,Some(flags.len()-1));
        emit("instance_depths",&words,b"",format!("\0\x01[{depth}]").as_bytes());
    }
    // The whole depth loop of route_instances.rs: kept depths, slots of a
    // component-framed arm and the ancestor walk, over seeded small plans.
    let mut seed=0x2545f491u32;
    let mut next=|n:u32|{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed%n};
    for _ in 0..48 {
        let arms=next(5) as usize;
        let mut plan=Plan::default();
        let mut words=vec![arms as u32,0];
        for i in 0..arms {
            let parent=if i>0 && next(3)!=0 {Some(next(i as u32) as usize)} else {None};
            let each=next(2)==1;
            let frame=next(4)==0;
            plan.regions.push(Region{kind:if each{RegionKind::Each}else{RegionKind::When},arm:parent});
            if frame {plan.component_def_frames.push(DefFrame{def:i});}
            words.extend([parent.map_or(0,|p|p as u32+1),each as u32,frame as u32]);
        }
        let count=next(4) as usize;
        let mut kept=vec![];
        for _ in 0..count {
            let owner=if arms>0 && next(4)!=0 {Some(next(arms as u32) as usize)} else {None};
            let depth=if next(4)==0 {Some(next(3) as usize)} else {None};
            plan.slots.push(Slot{owner});
            kept.push(depth);
            words.extend([owner.map_or(0,|a|a as u32+1),depth.map_or(0,|d|d as u32+1)]);
        }
        let reached:Vec<u32>=(0..count as u32).collect();
        let (depths,framed)=all_depths(&plan,&reached,&Kept(kept));
        let list=depths.iter().map(|d|d.to_string()).collect::<Vec<_>>().join(",");
        emit("instance_depths",&words,b"",format!("{}\x01[{list}]",framed as u8 as char).as_bytes());
    }
    for (pw,cw) in [(1u32,1u32),(u32::MAX-1,1),(u32::MAX,1),(u32::MAX,2),(u32::MAX,u32::MAX)] {
        let plan=Plan{routes:vec![Route{parent:None},Route{parent:Some(RouteId(0))}],
            route_splits:vec![Split{route:RouteId(0),width:pw,min_width:600,min_pane:0,max_pane:0},
                              Split{route:RouteId(1),width:cw,min_width:900,min_pane:0,max_pane:0}],
            ..Default::default()};
        let words=[2,0,0,0,0,0,0,u32::MAX,0,0,0,0,0,1,1,0,2,0,pw,600,0,0,1,cw,900,0,0];
        emit("split_style",&words,b"",declared(&plan,true,"").as_bytes());
    }
}

fn part_vectors(){
    for s in ["", "verdict='Accepted';","αverdict='Accepted';verdict='Accepted';","verdict='Refused';"]{
        for on in [false,true]{
            let mut answer=(s.len() as u32).to_le_bytes().to_vec();
            answer.extend(((on && s.contains("verdict='Accepted';")) as u32).to_le_bytes());
            answer.extend(wire_commit(on,s.into()).bytes());
            emit("history_part",&[0,1,1,0,on as u32],s.as_bytes(),&answer);
        }
        for id in [1,2]{
            let mut answer=(s.len() as u32).to_le_bytes().to_vec();
            answer.extend(0u32.to_le_bytes());
            answer.extend(wrap_init(&[(2,0)],id as usize,s.into()).bytes());
            emit("history_part",&[1,1,1,0,id,2],s.as_bytes(),&answer);
        }
    }
}

fn scan_vectors(){
    // Scanner cursor and partial match state are observable protocol words.
    for (mode,s,byte,pos,state) in [(1,"'a' a",97,4,1024),(1,"aa","b".as_bytes()[0] as u32,2,512),
        (1,"'a",97,2,39+512),(1,"'\\",97,2,39+256),(0,"'a'",97,1,1024)] {
        let mut answer=(pos as u32).to_le_bytes().to_vec();
        answer.extend((state as u32).to_le_bytes());
        emit("script_part",&[0,mode,0,0,byte],s.as_bytes(),&answer);
    }
    for (mode,last,s,state) in [(1,1,"aab",0),(0,1,"aab",2),(1,1,"aa",514),(1,0,"aa",1),(1,1,"ab",0)]{
        let mut answer=1u32.to_le_bytes().to_vec();
        answer.extend((state as u32).to_le_bytes());
        emit("script_part",&[1,mode,last,1],s.as_bytes(),&answer);
    }
}
