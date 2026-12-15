use super::*;
fn emit(label:&str,w:Vec<u32>){
    print!("{label} ");
    for x in w{for byte in x.to_le_bytes(){print!("{byte:02x}");}}
    println!();
}
fn wide(w:&mut Vec<u32>,x:u64){w.extend([x as u32,(x>>32) as u32]);}
fn charge_case(finish:bool,used:u64,a:u64,b:u64,limit:u32)->Result<u64,StepError>{
    let l=Limits{max_scratch_bytes:limit,..Default::default()};
    // CHARGE
}
fn control(flags:u32,length:usize,count:usize)->(bool,bool,u32,bool){
    let [fresh,pending,frontier,movers,ground,tested,culled,extra,expanded]=std::array::from_fn(|i|flags&(1<<i)!=0);
    let local=[None,Some(false),Some(true)][flags as usize%3];
    // FLAGS
}
fn stamp_case(seed:usize){
    let mut b=Buffers::default();
    b.epoch=[0,1,5,u32::MAX-1,u32::MAX][seed%5];
    let prior=(seed/4)%9;
    b.reserve(prior);
    b.awake.fill(9);b.visiting.fill(19);b.slot.fill(23);
    b.retry_since=Some(Revision(1));b.reopened=Some(Indices::Repaired);
    let n=seed%9;
    let mut w=vec![2,b.epoch,prior as _,n as _];
    let grown={
        // STAMP
    };
    w.extend([grown as u32,b.epoch,b.retry_since.is_none() as _,b.reopened.is_none() as _]);
    for i in 0..b.awake.len(){w.extend([b.awake[i],b.visiting[i],b.slot[i] as _])}
    emit("stamp",w)
}
fn transfer(seed:usize){
    let mut b=Buffers::default();
    let epoch=4;
    b.awake=(0..7).map(|i|if seed&(1<<i)!=0{epoch}else{3}).collect();
    let sensor=|i:u32|(i+seed as u32)%5==0;
    let mut w=vec![3];w.extend_from_slice(&b.awake);
    for i in 0..8{
        let a=EntityKey{index:i,generation:1};
        let z=EntityKey{index:i+1,generation:1};
        b.tested.push(Pair::new(a,z).unwrap());
        w.extend([i,i+1,sensor(i) as _,sensor(i+1) as _]);
    }
    // WAKES
    w.push(b.newly.len() as _);w.extend(b.newly);
    emit("wakes",w)
}
fn frame(old:V,u:V,t:V,n:V,t1:V,t2:V,seed:[f32;3],mu:f32)->Result<[f32;3],StepError>{
    // FRAME
}
fn vectors(w:&mut Vec<u32>,v:V){w.extend([v.x,v.y,v.z].map(f32::to_bits))}
fn sample(i:usize){
    let normal=[V::X,V::Y,V::Z,-V::X,V::new(0.6,0.8,0.)];
    let old=normal[i%5];let n=normal[i/5%5];
    let (u,t)=tangent_basis_3d(old);let (t1,t2)=tangent_basis_3d(n);
    let seed=[[2.,-3.,1.],[0.,0.,-0.],[-1.,4.,2.],[0.5,0.25,-0.75],[f32::INFINITY,1.,-1.]][i/25%5];
    let mu=[0.25,8.][i/125%2];
    let mut w=vec![4];for v in [old,u,t,n,t1,t2,vec3(seed)]{vectors(&mut w,v);}
    w.push(f32::to_bits(mu));
    match frame(old,u,t,n,t1,t2,seed,mu){
        Ok(v)=>{w.push(1);w.extend(v.map(f32::to_bits))},
        Err(StepError::Invalid("nonfinite scalar"))=>w.push(0),_=>panic!()
    }
    emit("impulse",w)
}
pub fn run(){
    for i in 0..512u32{
        let length=[0,32,33,64][i as usize%4];
        let count=[0,32,33,65,66,128][i as usize/4%6];
        let (a,b,c,d)=control(i,length,count);
        emit("control",vec![0,i,i%3,length as _,count as _,a as _,b as _,c,d as _]);
    }
    for finish in [false,true]{
        for used in [0,u64::MAX,64,1024]{
            for a in [0,1,4,u64::MAX]{
                for b in [0,1,2,u64::MAX]{
                    let limit=512;
                    let mut w=vec![1,finish as _,limit];
                    for x in [used,a,b]{wide(&mut w,x);}
                    match charge_case(finish,used,a,b,limit){
                        Ok(n)=>{w.push(0);wide(&mut w,n)},
                        Err(StepError::Overflow("scratch bytes"))=>w.push(1),
                        Err(StepError::Capacity{field:"max_scratch_bytes",required,limit:512})=>{w.push(2);wide(&mut w,required)},
                        _=>panic!()
                    }
                    emit("charge",w)
                }
            }
        }
    }
    for i in 0..90{stamp_case(i);}
    for i in 0..128{transfer(i);}
    for i in 0..250{sample(i);}
    for i in 0..24{
        let q=Quat{x:0.,y:0.,z:0.6,w:0.8};
        let v=V::new(i as f32-3.,-0.,i as f32*0.25);
        let mut w=vec![5];vectors(&mut w,v);
        w.extend([q.x,q.y,q.z,q.w].map(f32::to_bits));
        w.extend(array(v).map(f32::to_bits));vectors(&mut w,unrotate(q,v));
        emit("local",w)
    }
}
