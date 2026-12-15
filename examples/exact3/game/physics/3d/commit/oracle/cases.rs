use super::*;
fn emit(label:&str,w:Vec<u32>){
    print!("{label} ");
    for x in w{for byte in x.to_le_bytes(){print!("{byte:02x}");}}
    println!();
}
fn add(w:&mut Vec<u32>,x:u64){w.extend([x as u32,(x>>32) as u32]);}
fn impulses(v:ManifoldImpulse3D)->[u32;12]{
    std::array::from_fn(|i|[v.jn,v.jt1,v.jt2][i/4][i%4].to_bits())
}
fn row(r:Row)->Result<Vec<u32>,StepError>{
    let mut s=SolverScratch::default();
    s.rows.push(r);
    s.maps.push(Default::default());
    let mut report=StepReport::default();
    let mut work=Work::default();
    // ROW
    let mut v=impulses(s.maps[0].2).to_vec();
    v.extend([work.constraint_rows as u32,report.points as _,report.manifolds as _,report.support_points as _,report.support_manifolds as _]);
    Ok(v)
}
fn size(base:u64,removed:u64,added:u64,limit:u32)->Result<u64,StepError>{
    // SIZE
}
fn diagnostic(a:u64,b:u64,c:u64,d:u64)->Result<[u64;2],StepError>{
    let mut s=SolverScratch::default();
    s.ccd.clamped=b;
    s.degraded=d;
    let mut diagnostics=SolverDiagnostics{clamped_ccd:a,degraded_narrowphase:c,..Default::default()};
    // DIAG
    Ok([diagnostics.clamped_ccd,diagnostics.degraded_narrowphase])
}
fn hot(old:Option<(ManifoldImpulse3D,u32)>,v:ManifoldImpulse3D)->bool{
    // HOT
}
fn action(was:bool,present:bool,discontinuous:bool)->u32{
    // OBSERVE
}
fn key(k:&ManifoldKey)->[u32;6]{[k.low.index,k.low.generation,k.high.index,k.high.generation,k.low_subshape,k.high_subshape]}
fn make(x:usize)->ManifoldKey{
    ManifoldKey{low:EntityKey{index:(x>>5) as _,generation:(x>>4&1) as _},
        high:EntityKey{index:(3+(x>>3&1)) as _,generation:(x>>2&1) as _},low_subshape:(x>>1&1) as _,high_subshape:(x&1) as _}
}
fn diff(seed:usize){
    let mut s=SolverScratch::default();
    for i in 0..seed%17{
        s.previous.push(make((i*37+seed)%64));
        if i%3==0{s.previous.push(make((i*37+seed)%64));}
    }
    for i in 0..64{if (i+seed)%5==0{s.maps.push((make(i),None,Default::default(),None,0));}}
    if seed>=68{
        s.previous=(0..4).rev().map(|i|make(i+4*(seed-68))).collect();
        s.maps.clear();
    }
    let remove=&mut s.previous;
    let mut w=vec![1,remove.len() as _,s.maps.len() as _];
    w.extend(remove.iter().flat_map(key));w.extend(s.maps.iter().flat_map(|m|key(&m.0)));
    // REMOVE
    w.push(remove.len() as _);w.extend(remove.iter().flat_map(key));
    emit("remove",w)
}
pub fn run(){
    let values=[0u32,0x80000000,1,0x807fffff,0x3f800000,0xbf000000,0x7f7fffff,0xff800000,0x7f800000,0x7fc01000];
    for n in 0..192{
        let mut r=Row{count:n%5,..Default::default()};
        if n%7==0{r.joint=Some(Entity{index:1,generation:0});r.count=1;}
        let src:[u32;12]=std::array::from_fn(|i|values[(i*5+n+i/4)%(if n<96{7}else{10})]);
        for i in 0..4{r.j[i]=f32::from_bits(src[i]);r.t[i]=[f32::from_bits(src[i+4]),f32::from_bits(src[i+8])];}
        let mut w=vec![0,r.joint.is_some() as _,r.count as _];
        w.extend(src);
        match row(r){Ok(words)=>{w.push(1);w.extend(words)},Err(StepError::Invalid("nonfinite scalar"))=>w.push(0),_=>panic!()}
        emit("receipt",w);
        if n<68{diff(n);}
    }
    for n in 0..48{
        let mut v=ManifoldImpulse3D::default();
        let old=(n<36).then_some((v,0));
        if n<24{let a=[&mut v.jn,&mut v.jt1,&mut v.jt2][n%3].as_mut_slice();a[n/3%4]=if n<12{-0.0}else{1.0};}
        let mut w=vec![2,old.is_some() as _];w.extend(impulses(v));w.push(hot(old,v) as _);
        emit("hot",w)
    }
    for n in 0..8{emit("observe",vec![3,n,action(n&1!=0,n&2!=0,n&4!=0)])}
    for a in [0,1,6,u32::MAX as u64,u64::MAX-1,u64::MAX]{
        for b in [0,1,6,u64::MAX]{
            for c in [0,1,6,u64::MAX]{
                let mut w=vec![4];for x in [a,b,c]{add(&mut w,x);}
                let limit=6;
                w.push(limit);
                match size(a,b,c,limit){
                    Ok(x)=>{w.push(0);add(&mut w,x)},
                    Err(StepError::Overflow("manifolds"))=>w.push(1),
                    Err(StepError::Capacity{field:"max_manifolds",required,limit:6})=>{w.push(2);add(&mut w,required)},
                    _=>panic!()
                }
                emit("size",w);
                let mut w=vec![5];for x in [a,b,c,b]{add(&mut w,x);}
                match diagnostic(a,b,c,b){
                    Ok([x,y])=>{w.push(1);add(&mut w,x);add(&mut w,y)},
                    Err(StepError::Overflow("clamped CCD"))=>w.push(0),_=>panic!()
                }
                emit("diagnostics",w)
            }
        }
    }
    for seed in 68..84{diff(seed);}
}
