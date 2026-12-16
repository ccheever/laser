fn describe(t:&Tree,w:&mut Vec<u32>){
    w.extend([t.root as u32,t.nodes.len() as u32,t.free.len() as u32,t.leaves.len() as u32,
        t.moved.len() as u32,t.overlaps.len() as u32,t.listed as u32,t.partial_listings,t.visits.get() as u32]);
    let mut hash=2166136261_u32;
    let mut take=|x:u32|hash=(hash^x).wrapping_mul(16777619);
    for node in &t.nodes{
        for p in [node.aabb.min,node.aabb.max]{for x in [p.x,p.y,p.z]{take(x.to_bits());}}
        for x in [node.parent,node.children[0],node.children[1]]{take(x as u32);}
        take(node.height);take(node.first);
    }
    for &x in &t.free{take(x as u32);}
    for &x in &t.leaves{take(x as u32);}
    for &x in &t.moved{take(x);}
    for &(i,j) in &t.overlaps{take(i);take(j);}
    w.push(hash);
}

fn slot_extent(view:&Derived,limit:u32)->usize {
    if view.slots.len()>limit as usize {
        view.slots.iter().rposition(Option::is_some).map_or(0,|i|i+1)
    } else {
        view.slots.len()
    }
}

fn neighbor_list(index:&Derived,id:u32,mode:u32)->Vec<Pair>{
    let mut output=vec![];
    match mode{
        0=>index.neighbors(id,|_|true,&mut output),
        1=>index.neighbors(id,|j|j>id,&mut output),
        _=>index.neighbors(id,|j|j>id||j%2!=0,&mut output),
    }
    output
}

type ProbeCold=ColdNeighbors;

fn apply_probe(read:&JointRead<Joint3D>,list:&mut Vec<(Entity,Joint3D)>,known:bool,limit:u32,
    mut event:impl FnMut(Entity,Joint3D,bool,ManifoldKey))->Result<(),StepError>{
    if known{return read.apply(list,|_,_,_|Ok(()));}
    // ORIGINAL JOINT CHECKS
    read.apply(list,|e,j,add|{
        let [a,b]=j.endpoints;
        event(e,j,add,boundary::key(Pair::new(a,b)?,u32::MAX-1,e.index));
        Ok(())
    })
}

type SavedProbe=SavedPairs<ManifoldMeta3D>;

fn observe_endpoint(mut proxy:Proxy)->bool{
    let body=proxy.body;
    let collider=proxy.collider;
    // ORIGINAL ENDPOINT
    proxy.body.endpoint_moves
}

fn observe_shape(body:&mut Body,parts:&mut Geometry,child:bool,relative:Pose,c:PhysicsConfig)
    ->Result<(f32,Geometry),StepError>{
    // ORIGINAL PROXY SHAPE
    Ok((core_reach,placed))
}

fn observe_classification(state:&mut Derived,revision:Revision,old:&Vec<u32>,targets:&Vec<u32>){
    let rebuild=state.since.is_none();
    // ORIGINAL CLASSIFICATION
}

type KeyProbe=exact_game_core::PagedMap<EntityKey,()>;
fn observe_lower(set:&KeyProbe,key:EntityKey)->Option<EntityKey>{
    set.range(&key).next().map(|(&id,_)|id)
}
