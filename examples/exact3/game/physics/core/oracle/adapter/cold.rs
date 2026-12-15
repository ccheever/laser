fn pc_id(k:EntityKey)->u64{(u64::from(k.index)<<32)|u64::from(k.generation)}
fn pc_unpack(v:u64)->EntityKey{EntityKey{index:(v>>32) as u32,generation:v as u32}}
fn pc_manifold(v:crate::ffi::PcKey)->ManifoldKey{
    ManifoldKey{low:pc_unpack(v.low),high:pc_unpack(v.high),low_subshape:v.i,high_subshape:v.j}
}
fn pc_cold(state:RebuildState,quota:u32,mut find_low:impl FnMut(EntityKey)->Option<EntityKey>,
    mut candidate:impl FnMut(Pair)->Option<(Pair,[usize;2],Option<u32>)>,
    mut seek:impl FnMut(Pair,(usize,usize))->Option<(usize,usize)>,out:&mut Vec<ManifoldKey>)->Option<ManifoldKey>{
    use crate::ffi::*;
    out.clear();
    let k=state.cursor;
    let key=PcKey{low:pc_id(k.low),high:pc_id(k.high),i:k.low_subshape,j:k.high_subshape};
    let mut c=pc_cold_begin(state.pending!=0,&key,quota).unwrap();
    loop{
        let req=c.request;
        let pair=Pair{low:pc_unpack(req.low),high:pc_unpack(req.high)};
        let response=match c.action{
            0=>return c.more.then(||pc_manifold(c.cursor)),
            1|4=>find_low(pair.low).map(|k|(pc_id(k),0,0,0,None)),
            2=>candidate(pair).map(|(p,[rows,cols],following)|(pc_id(p.low),pc_id(p.high),rows,cols,following)),
            3=>seek(pair,(req.i as usize,req.j as usize)).map(|(i,j)|(0,0,i,j,None)),
            _=>unreachable!(),
        };
        let (a,b,i,j,following)=response.unwrap_or_default();
        c=pc_cold_step(&c,response.is_some(),a,b,i.try_into().unwrap(),j.try_into().unwrap(),following.is_some(),following.unwrap_or_default()).unwrap();
        if c.emit{out.push(pc_manifold(c.output));}
    }
}
