use super::*;
fn emit(name:&str,row:Vec<u32>){
    print!("{name} ");
    for word in row{for x in word.to_le_bytes(){print!("{x:02x}");}}
    println!();
}
fn v(w:&mut Vec<u32>,v:V){w.extend([v.x,v.y,v.z].map(f32::to_bits));}
fn key()->ManifoldKey{
    boundary::key(Pair{low:EntityKey{index:1,generation:2},high:EntityKey{index:2,generation:1}},0,0)
}
fn impact(i:usize){
    let ids=[0,1];
    let mut sweep:Sweep=(key(),ids,0.,V::ZERO,[Support::Open,Support::Responded,Support::Impact,Support::Manifold][i%4]);
    let vn=[-2.,-0.5,-0.125,-0.01,0.,0.125,-f32::MAX,f32::NAN][(i/4)%8];
    let k=[0.5,1.,2.,0.,16.,f32::MAX][i%6];
    let restitution=[0.,0.25,1.][(i/2)%3];
    let c=PhysicsConfig{linear_sleep_speed:0.125,restitution_threshold:0.5,..Default::default()};
    let n=[V::X,V::Y,V::Z,V::new(0.6,0.8,0.)][(i/3)%4];
    let f=[V::new(1.,0.5,-0.25),V::new(0.,1.,0.125)];
    let friction=[[0.,0.25],[0.625,0.25],[1.,1.],[8.,4.]][(i/5)%4];
    let mut w=vec![0,sweep.4 as u32];
    w.extend([vn,k,restitution,c.linear_sleep_speed,c.restitution_threshold,friction[0],friction[1]].map(f32::to_bits));
    for p in [n,f[0],f[1]]{v(&mut w,p);}
    let mut b=ids.map(|j|{
        let x=(i as f32+1.)/32.;
        let mut body=Body::default();
        body.v=V::new(j as f32,x,0.25);
        body.spin=V::new(x,-1.,j as f32);
        body.mass.inv_mass=if j==0{0.125}else{0.5};
        body.inertia=[1.,2.,3.,0.25,-0.125,0.0625];
        v(&mut w,body.v);v(&mut w,body.spin);
        w.push(body.mass.inv_mass.to_bits());w.extend(body.inertia.map(f32::to_bits));
        body
    });
    let flight=ids.map(|j|Flight{clamped:i%7==j,..Default::default()});
    w.extend(flight.map(|f|f.clamped as u32));
    let mut solve=||->Result<(bool,f32,bool,V),StepError>{
        let [mut x,mut y]=b;
        // STRIKE
        for (end,i) in ids.into_iter().enumerate(){
            let body=&mut b[i];
            // KICK
        }
        Ok((struck,impulse,slow,push))
    };
    match solve(){
        Err(StepError::Invalid("nonfinite scalar"))=>w.extend([1,sweep.4 as u32]),
        Err(e)=>panic!("{e:?}"),
        Ok((struck,impulse,slow,push))=>{
            w.extend([0,sweep.4 as u32,struck as _,impulse.to_bits(),slow as _]);
            v(&mut w,push);
            for body in b{v(&mut w,body.v);v(&mut w,body.spin);}
        }
    }
    emit("impact",w)
}
fn plan(i:usize){
    let mut w=vec![1];
    let ids=[0,1];
    let sweep:Sweep=(key(),ids,0.,V::ZERO,Support::Open);
    let mut b=[Body::default();2];
    let flight=ids.map(|j|{
        let m=(i*13+j*11+i/7)%31;
        let other=1-j;
        let z=&mut b[j];
        z.rigid.motion_kind=if m%2==1{2}else{1};
        if m%4==0{z.target=Some(Pose::IDENTITY);z.endpoint_moves=true;}
        let mut f=Flight{at:if m%4==1{0.25}else{0.},clamped:m%5==0,advances:(m%4) as _,..Default::default()};
        if m%6==0{f.anchor=Some(sweep.0);}
        if m%3==0{f.carrier=Some((if m%2==0{other}else{2},wide::Anchor::new(Pose::IDENTITY,Pose::IDENTITY,0.,false,false)));}
        w.extend([z.dynamic() as _,f.clamped as _,z.moving_prescription() as _,f.anchor.is_some() as _,f.carrier.is_some() as _,f.carrier.is_some_and(|c|c.0==other) as _,f.advances,f.at.to_bits()]);
        f
    });
    let refused=i%5==3;
    let l=Limits{max_ccd_advances:4,..Default::default()};
    let dt=[0.,0.00001,0.03125,0.125,0.25,0.5,1.][i%7];
    let clock=0.5f32;
    let h=1f32;
    let remaining=h-clock;
    let count=if i%3==0{0}else{4-flight[0].advances.max(flight[1].advances)};
    let hit=if i%4==0{Event::Impact(Hit(V::X,[V::ZERO;2],0.,1.))}else{Event::Clamp(V::Y)};
    let prior=(i%3!=2).then_some(if i%2==0{0.125}else{0.5});
    let first=prior.map(|t|(t,hit));
    w.extend([refused as _,l.max_ccd_advances,prior.is_some() as _,prior.unwrap_or(0f32).to_bits(),clock.to_bits(),f32::to_bits(dt),h.to_bits(),count,matches!(hit,Event::Clamp(_)) as _]);
    let (writable,skip,cap,limit,earlier,next,spent,revisit,plane,least)={
        // PLAN
    };
    w.extend([writable as _,skip as _,cap,limit.to_bits(),earlier as _,next.to_bits(),spent as _,revisit as _,plane as _,least.to_bits()]);
    emit("plan",w)
}
pub fn run(){
    for i in 0..240{impact(i);plan(i);}
}
