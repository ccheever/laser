fn describe(t:&Tree,w:&mut Vec<u32>){
    let mut head=t.snapshot();
    head[6]=t.listed as u64;
    head[8]=t.visits.get();
    w.extend(head[..9].iter().map(|&n|n as u32));
    let mut hash=2166136261u32;
    let mut take=|v:u64|hash=(hash^v as u32).wrapping_mul(16777619);
    for i in 0..head[1]{
        let row=t.read(0,(i/2) as u32);
        let start=(i%2) as usize*11;
        for &x in &row[start..start+11]{take(x);}
    }
    for i in 0..head[2]{take(t.read(0,(i/2) as u32)[22+(i%2) as usize]);}
    for i in 0..head[3]{take(t.read(0,i as u32)[24]);}
    for i in 0..head[4]{take(t.read(1,i as u32)[0]);}
    for i in 0..head[5]{
        let value=t.read(2,(i/17) as u32)[(i%17) as usize];
        take(value>>32);
        take(value);
    }
    w.push(hash)
}

fn slot_extent(view:&Derived,limit:u32)->usize {
    view.slot_snapshot(limit).1
}

fn neighbor_list(index:&Derived,id:u32,mode:u32)->Vec<Pair>{
    let mut output=vec![];
    index.neighbors(id,mode,|j|j%2==0,&mut output);
    output
}

type ProbeCold=KColdNeighbors;

use crate::broadphase::joint_update as apply_probe;

type SavedProbe=SavedView;

fn observe_endpoint(proxy:Proxy)->bool{
    crate::broadphase::probe_endpoint(&proxy)
}

fn observe_shape(body:&mut Body,parts:&mut Geometry,child:bool,relative:Pose,c:PhysicsConfig)
    ->Result<(f32,Geometry),StepError>{
    crate::broadphase::prepare_proxy(body,parts,child,relative,c)
}

fn observe_classification(state:&mut Derived,revision:Revision,old:&Vec<u32>,targets:&Vec<u32>){
    state.classify_rows(revision,false,old,targets)
}

type KeyProbe=crate::broadphase::ColliderKeys;
fn observe_lower(set:&KeyProbe,key:EntityKey)->Option<EntityKey>{set.lower_bound(key)}
