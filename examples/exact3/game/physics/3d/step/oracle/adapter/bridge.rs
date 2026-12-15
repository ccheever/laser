use group_bridge as kg;
fn kv(v:V)->kg::GMV3{kg::GMV3{x:v.x,y:v.y,z:v.z}}
pub(super) fn canonical(v:V)->[f32;3]{
    let w=kg::p3_array(kv(v)).unwrap();
    [w.x,w.y,w.z]
}
pub(super) fn inverse(q:Quat,v:V)->V{
    let w=kg::p3_unrotate(kg::GMQuat{x:q.x,y:q.y,z:q.z,w:q.w},kv(v)).unwrap();
    V::new(w.x,w.y,w.z)
}
fn charge(l:&Limits,finish:bool,used:u64,a:u64,b:u64)->Result<u64,StepError>{
    let mut size=[0];
    match kg::p3_step_charge(finish,l.max_scratch_bytes,used,a,b,&mut size).unwrap(){
        0=>Ok(size[0]),
        1=>Err(StepError::Overflow("scratch bytes")),
        2=>Err(StepError::Capacity{field:"max_scratch_bytes",required:size[0],limit:l.max_scratch_bytes.into()}),
        _=>unreachable!()
    }
}
fn stamp(b:&mut Buffers,n:usize)->usize{
    let prior=b.awake.len().try_into().unwrap();
    b.awake.resize(n,0);
    b.visiting.resize(n,0);
    b.slot.resize(n,0);
    let mut slots:Vec<_>=b.slot.iter().map(|&x|x as u64).collect();
    let mut info=[0;2];
    b.epoch=kg::p3_stamp_step(b.epoch,prior,&mut b.awake,&mut b.visiting,&mut slots,&mut info).unwrap();
    assert_ne!(b.epoch,0);
    for (x,y) in b.slot.iter_mut().zip(slots){*x=y as usize;}
    if info[1]!=0{
        b.retry_since=None;
        b.reopened=None;
        b.cold_neighbors.reset();
    }
    info[0] as usize
}
fn wakes(awake:&[u32],epoch:u32,pairs:&[Pair],sensor:impl Fn(u32)->bool,newly:&mut Vec<u32>){
    let input:Vec<_>=pairs.iter().flat_map(|p|{
        let (a,b)=(p.low.index,p.high.index);
        [a,b,sensor(a) as u32,sensor(b) as u32]
    }).collect();
    let mut result=vec![0;pairs.len()];
    let n=kg::p3_step_wakes(awake,&input,epoch,&mut result).unwrap();
    newly.extend_from_slice(&result[..n as usize]);
}
fn transport(old:V,u:V,t:V,n:V,t1:V,t2:V,seed:[f32;3],mu:f32)->Result<[f32;3],StepError>{
    let mut result=[0.;3];
    if !kg::p3_reproject(kv(old),kv(u),kv(t),kv(n),kv(t1),kv(t2),kv(vec3(seed)),mu,&mut result).unwrap(){
        return Err(StepError::Invalid("nonfinite scalar"))
    }
    Ok(result)
}
fn idle(fresh:bool,pending:bool,frontier:bool,movers:bool,ground:bool)->bool{
    kg::p3_step_idle(fresh,pending,frontier,movers,ground).unwrap()
}
fn batch_test(n:usize,count:usize)->bool{
    kg::p3_step_batch(n as u64,count as u64).unwrap()
}
fn rediscover(local:Option<bool>,tested:bool,culled:bool,extra:bool)->u32{
    kg::p3_rediscover(local.map_or(0,|x|1+x as u32),tested,culled,extra).unwrap()
}
fn retry(ground:bool,expanded:bool,n:usize,size:usize)->bool{
    kg::p3_step_retry(ground,expanded,n as u64,size as u64).unwrap()
}
