use super::*;
fn emit(name:&str,data:Vec<u32>){
    print!("{name} ");
    for word in data{for byte in word.to_le_bytes(){print!("{byte:02x}");}}
    println!();
}
fn v(words:&mut Vec<u32>,p:V){words.extend([p.x,p.y,p.z].map(f32::to_bits));}
fn q(words:&mut Vec<u32>,r:Quat){words.extend([r.x,r.y,r.z,r.w].map(f32::to_bits));}
fn pose(words:&mut Vec<u32>,p:Pose){v(words,p.translation);q(words,p.rotation);v(words,p.scale);}
fn mass(words:&mut Vec<u32>,m:MassProps3D){
    words.extend(m.local_centre.map(f32::to_bits));words.push(m.inv_mass.to_bits());
    words.extend(m.inv_inertia.map(f32::to_bits));
}
fn reason(e:StepError)->u32{
    let StepError::Invalid(why)=e else{panic!("{e:?}")};
    ["","nonfinite scalar","quaternion","rigid pose","missing rigid pose","parented root",
     "body coefficients","inverse inertia","reserved body flags","body","kinematic target",
     "body mass properties","body central inertia","inertia of a locked oblique axis",
     "kinematic velocity turns at least half a turn","static terrain body","body shape","physics resources not set"].iter().position(|s|*s==why).expect(why) as u32
}
fn snapshot(w:&mut Vec<u32>,b:&Body){
    pose(w,b.pose);
    w.push(b.target.is_some() as _);pose(w,b.target.unwrap_or_default());
    mass(w,b.mass);v(w,b.p);q(w,b.rot);
    w.push(match b.axes{tumble::Axes::Free=>0,tumble::Axes::Steady=>1,tumble::Axes::Singular=>2});
    v(w,b.spin);
    w.push(b.momentum.is_some() as _);
    for x in b.momentum.map_or([0.;3],|p|p.0){w.extend([x.to_bits() as u32,(x.to_bits()>>32) as u32]);}
    w.extend(b.inertia.map(f32::to_bits));v(w,b.v);v(w,b.prescribed_linear);
    w.extend([b.endpoint_moves as u32,b.wake as u32,b.radius.to_bits()]);
    w.extend([b.dynamic() as u32,b.moving_prescription() as u32,b.awake() as u32]);
    v(w,b.centre_offset());w.push(b.angular_component().to_bits());
}
fn at(i:usize)->Body{
    let x=i as f32/13.-4.;
    let mut b=Body::default();
    b.pose=Pose{translation:V::new(x,-0.25,1.),rotation:Quat::from_axis_angle(V::X,x*0.1),scale:V::ONE};
    b.rigid.motion_kind=if i%4==1{1}else{2};
    if i%4==1{b.target=Some(Pose::IDENTITY);}
    b.mass.inv_mass=0.5;
    b.mass.local_centre=[0.125,0.375,-0.0625];
    b.mass.inv_inertia=match i%3{
        0=>[1.,2.,3.,0.,0.,0.],
        1=>[1.,1.,1.,0.,0.,0.],
        _=>[0.,1.,0.,0.,0.,0.]
    };
    b.saved.linear=[1.,x,-2.];
    b.saved.angular=[x,0.5,-0.25];
    b.axes=tumble::Axes::of(b.mass.inv_inertia);
    b.sync();
    b.prescribed_linear=V::new(0.5,1.,x);
    b
}
fn body_input(w:&mut Vec<u32>,b:Body){
    w.extend([0u32;4]);
    v(w,b.prescribed_linear);pose(w,b.pose);pose(w,b.target.unwrap_or_default());
    w.extend([b.target.is_some() as u32,b.rigid.motion_kind as u32,0,0]);
    w.extend([b.rigid.gravity_scale,b.rigid.linear_damping,b.rigid.angular_damping].map(f32::to_bits));
    mass(w,b.mass);
    for x in [b.force.force,b.force.torque,b.saved.linear,b.saved.angular]{w.extend(x.map(f32::to_bits));}
    w.extend([0,0,b.id.index,b.id.generation]);
}
fn sample(i:usize){
    let (b,c)=(at(i),at(i+1));
    let time=[0.,0.0625,0.125,0.1875,0.25,0.5][(i/4)%6];
    let clamped=i%7==2;
    let carried=i%3!=1;
    let round=i%2==0;
    let translating=i%5==1;
    let hold=wide::Anchor::new(c.pose,b.pose,0.125,round,translating);
    let f=Flight{at:0.0625,turn:tumble::Turn::new(&b,0.5),clamped,carrier:carried.then_some((1,hold)),..Default::default()};
    let g=Flight{at:0.1875,..Default::default()};
    let mut w=vec![];
    body_input(&mut w,b);body_input(&mut w,c);
    w[1]=f32::to_bits(time);
    w[2]=clamped as u32;w[3]=carried as u32;
    w[62]=round as u32;w[63]=translating as u32;
    let mut moved=b;
    match carry(&mut moved,&c,hold,time,f.turn){
        Ok(())=>{w.push(0);snapshot(&mut w,&moved);}
        Err(e)=>w.push(reason(e))
    }
    match at_time(&Derived::default(),&[b,c],&[f,g],(0,2.25),time){
        Ok((result,linear,r))=>{w.push(0);snapshot(&mut w,&result);v(&mut w,linear);w.push(r.to_bits());}
        Err(e)=>w.push(reason(e))
    }
    emit("flight",w);
}
fn cache(i:usize){
    let mut c=SweepCache::new();
    let mut f=[Flight::default();66];
    let pair=[i%66,(i+3)%66];
    let si=if i%9==1{128}else{i%128};
    if i%10==2 || i%10==3{
        f[pair[i%2]].carrier=Some((0,wide::Anchor::new(Pose::IDENTITY,Pose::IDENTITY,0.,false,false)));
    }
    let touch=if i%2==0{pair[0]}else{pair[1]};
    let n=if i==0{65535}else{i%5};
    let mut w=vec![1,si as u32,pair[0] as u32,pair[1] as u32,
        f[pair[0]].carrier.is_some() as u32,f[pair[1]].carrier.is_some() as u32,touch as u32,n as u32];
    let tag=c.tag(si,pair,&f);
    w.extend([tag,c.is_clear(si,tag) as u32]);
    c.mark_clear(si,tag);
    w.push(c.is_clear(si,tag) as u32);
    for _ in 0..n{c.touch(touch);}
    let next=c.tag(si,pair,&f);
    w.extend([next,c.is_clear(si,next) as u32,c.is_clear(si,tag) as u32]);
    c.invalidate_all();
    w.extend([c.tag(si,pair,&f),c.is_clear(si,tag) as u32]);
    emit("cache",w);
}
fn plane(i:usize){
    let gap=[0.,-0.015625,0.25,1.,2.,f32::NAN,f32::INFINITY][i%7];
    let closing=[0.,-0.25,0.5,1.25,16.][(i/7)%5];
    let left=[-0.,0.25,2.,-1.][(i/13)%4];
    let elapsed=[0.,0.5,1.][i%3];
    let values:[f32;4]=match (i/3)%6{
        0=>[0.,0.,0.,0.],
        1=>[0.0625,0.125,0.25,0.125],
        2=>[0.01,2.,2.,0.01],
        3=>[0.125,2.,3.,4.],
        4=>[0.125,0.125,0.125,0.125],
        _=>[f32::NAN;4],
    };
    let trace=std::cell::RefCell::new(Vec::new());
    let dt=super::super::search::plane_time(gap,closing,elapsed,left,|t|{
        let mut v=trace.borrow_mut();
        let value=values[v.len()];
        v.push(t.to_bits());value
    });
    let trace=trace.into_inner();
    let mut w=vec![2];w.extend([gap,closing,elapsed,left].map(f32::to_bits));w.extend(values.map(f32::to_bits));
    w.extend([dt.to_bits(),trace.len() as u32]);w.extend(trace);
    emit("plane",w);
}
pub fn run(){
    for i in 0..144{sample(i);cache(i);}
    for i in 0..280{plane(i);}
    for i in 0..144{turn(i);}
    for i in 0..480{axis(i);}
}
fn turn(i:usize){
    use exact_game_collide::{Collider,Shape};
    let mut w=vec![3];
    let mut start=[at(i),at(i+1)];
    let speed=[0.,0.5,2.,16.,-0.125][i%5];
    let rates=[V::Z*(i%4) as f32,V::Y*((i/2)%3) as f32];
    let linear=[V::X*speed,V::Y*((i%3) as f32*0.125)];
    let x=[0.25,0.5,0.5078125,0.75,1.,2.,5.,32.][(i/3)%8];
    let n=V::X;
    let left=[0.5,1.,0.125][i%3];
    let lower=if i%9==0{left}else if i%11==0{0.125}else{0.};
    let eps=0.001;
    let slop=[0.,0.03125,-0.03125][(i/5)%3];
    let half=V::new(0.25,0.5,0.75);
    let shape=[0,1].map(|j|{
        let b=&mut start[j];
        b.pose=Pose{translation:V::X*(j as f32*x),..Pose::IDENTITY};
        b.rot=b.pose.rotation;
        b.p=b.pose.translation+V::Z*0.25;
        b.rigid.motion_kind=if i%17==0{1}else{2};
        let collider=Collider::new(Shape::Box{half});
        let parts=Geometry::from_shape(collider,None,None,b.rigid.motion_kind).unwrap();
        let placed=parts.placed(b);
        let inputs=inputs::Inputs{mass:None,shape:None,pose:None,relative:Pose::IDENTITY};
        let reach=1.+j as f32*0.25;
        pose(&mut w,b.pose);v(&mut w,b.p);v(&mut w,linear[j]);v(&mut w,rates[j]);
        w.extend([reach.to_bits(),b.target.is_some() as _,b.dynamic() as _]);
        Proxy{id:b.id,body:*b,collider:Some(collider),material:Default::default(),rolling:0.,
              core_reach:reach,bound:placed.bounds(0.),placed,parts,inputs}
    });
    v(&mut w,half);v(&mut w,n);
    w.extend([lower,left,eps,slop].map(f32::to_bits));
    let trace=std::cell::RefCell::new(Vec::new());
    let motion=[0,1].map(|j|(start[j],linear[j],shape[j].core_reach));
    let mut probes=0;
    let t=turning_counted(motion,(n,rates),(lower..=left,eps,slop),[(&shape[0],0),(&shape[1],0)],|dt|{
        let mut seen=trace.borrow_mut();
        seen.push(dt.to_bits());
        Ok([0,1].map(|j|{
            let mut b=start[j];
            b.pose.translation+=linear[j]*dt;
            b.rot=Quat::from_axis_angle([V::Z,V::Y][j],rates[j].length()*dt);
            b.pose.rotation=b.rot;
            pose(&mut seen,b.pose);
            b
        }))
    },&mut probes).unwrap();
    let trace=trace.into_inner();
    w.extend([t.to_bits(),(trace.len()/21) as _]);w.extend(trace);
    emit("turning",w.clone());
    if i%4==0 {w[0]=5;w.push(probes as u32);emit("probes",w);}
}
