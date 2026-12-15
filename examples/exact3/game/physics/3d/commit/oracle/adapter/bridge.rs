use group_bridge as kg;
fn receipt(s:&mut SolverScratch,report:&mut StepReport,work:&mut Work)->Result<(),StepError>{
    for r in &s.rows{
        let mut src=[0;12];
        for i in 0..4{
            src[i]=r.j[i].to_bits();
            src[4+i]=r.t[i][0].to_bits();
            src[8+i]=r.t[i][1].to_bits();
        }
        let mut w=[0;17];
        if !kg::p3_receipt(r.joint.is_some(),r.count.try_into().unwrap(),&src,&mut w).unwrap(){
            return Err(StepError::Invalid("nonfinite scalar"))
        }
        work.constraint_rows+=u64::from(w[12]);
        if w[14]!=0{
            s.maps[r.locator].2=ManifoldImpulse3D{
                jn:std::array::from_fn(|i|f32::from_bits(w[i])),
                jt1:std::array::from_fn(|i|f32::from_bits(w[4+i])),
                jt2:std::array::from_fn(|i|f32::from_bits(w[8+i]))};
            #[cfg(physics_profile)]
            s.profile.contact(r.count,w[15] as usize);
        }
        report.points+=u64::from(w[13]);
        report.manifolds+=u64::from(w[14]);
        report.support_points+=u64::from(w[15]);
        report.support_manifolds+=u64::from(w[16]);
    }
    Ok(())
}
fn decide(was:bool,present:bool,discontinuous:bool)->u32{
    kg::p3_observation(was,present,discontinuous).unwrap()
}
fn is_hot(old:Option<(ManifoldImpulse3D,u32)>,v:ManifoldImpulse3D)->bool{
    let bits=|x:ManifoldImpulse3D|[x.jn,x.jt1,x.jt2].map(|a|a.map(f32::to_bits));
    let before=old.map(|p|bits(p.0));
    kg::p3_hot_impulse(before.as_ref().map_or(&[][..],|a|a.as_flattened()),bits(v).as_flattened()).unwrap()
}
fn counts(base:u64,removed:u64,added:u64,limit:u32,field:&'static str,stage:&'static str)->Result<u64,StepError>{
    let mut size=[0];
    let limit=u64::from(limit);
    match kg::p3_commit_size(base,removed,added,limit,&mut size).unwrap(){
        0=>Ok(size[0]),1=>Err(StepError::Overflow(stage)),
        2=>Err(StepError::Capacity{field,required:size[0],limit}),_=>unreachable!()
    }
}
fn diagnose(d:&mut SolverDiagnostics,clamped:u64,degraded:u64)->Result<(),StepError>{
    let mut dst=[0;2];
    if !kg::p3_diagnostics(d.clamped_ccd,clamped,d.degraded_narrowphase,degraded,&mut dst).unwrap(){
        return Err(StepError::Overflow("clamped CCD"))
    }
    [d.clamped_ccd,d.degraded_narrowphase]=dst;
    Ok(())
}
fn removed_keys(remove:&mut Vec<ManifoldKey>,maps:&[MapRow]){
    let key=|k:ManifoldKey|[k.low.index,k.low.generation,k.high.index,k.high.generation,k.low_subshape,k.high_subshape];
    let mut old:Vec<_>=remove.iter().flat_map(|k|key(*k)).collect();
    let live:Vec<_>=maps.iter().flat_map(|r|key(r.0)).collect();
    let mut tmp=vec![0;old.len()];
    let len=kg::p3_remove(&mut old,&mut tmp,&live).unwrap();
    assert_ne!(len,u32::MAX);
    remove.clear();
    remove.extend(old.chunks_exact(6).take(len as usize).map(|r|ManifoldKey{
        low:EntityKey{index:r[0],generation:r[1]},high:EntityKey{index:r[2],generation:r[3]},
        low_subshape:r[4],high_subshape:r[5]}));
}
