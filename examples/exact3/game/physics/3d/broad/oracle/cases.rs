use super::*;
fn put(w:&mut Vec<u32>,b:Aabb){
    for p in [b.min,b.max]{w.extend([p.x,p.y,p.z].map(f32::to_bits));}
}
fn trace(limit:Option<usize>,stale:bool,ops:&[(u32,u32,Aabb)]){
    let mut t=Tree::default();
    t.stale=stale;
    t.pair_bound=limit;
    let mut w=vec![limit.is_some() as u32,limit.unwrap_or(0) as u32,stale as u32,ops.len() as u32];
    for &(op,id,b) in ops{
        w.extend([op,id]);put(&mut w,b);
        let at=w.len();
        w.push(0);
        match op{
            0=>t.update(id,b),
            1=>t.remove(id),
            2=>t.query(b,|j|w.push(j)),
            3=>t.overlapping(|a,b|w.extend([a,b])),
            _=>unreachable!()
        }
        w[at]=(w.len()-at-1) as u32;
        describe(&t,&mut w);
    }
    print!("tree ");
    for value in w{for b in value.to_le_bytes(){print!("{b:02x}");}}
    println!();
}
fn area(x:f32,y:f32,z:f32,r:f32)->Aabb{
    let p=V::new(x,y,z);
    Aabb{min:p-V::splat(r),max:p+V::splat(r)}
}
pub(super) fn run(){
    revision_cases();
    collider_cases();
    incident_cases();
    joint_cases();
    marked_cases();
    dirty_cases();
    population_cases();
    repair_cases();
    support_cases();
    indexed_cases();
    selection_cases();
    saved_cases();
    family_cases();
    owner_cases();
    expansion_cases();
    retry_cases();
    neighbor_cases();
    let all=area(0.,0.,0.,256.);
    let a=area(0.,0.,0.,1.);
    let b=area(3.,0.,0.,1.);
    let see=(2,0,all);
    let list=(3,0,all);
    trace(None,false,&[see,list,(1,u32::MAX,a),(0,0,a),see,list,(0,0,a),(0,0,b),see,list,(1,0,a),(1,0,a),see,list]);
    for n in [1,2,3,4,8,9,12,16,20,24]{
        let mut events=vec![];
        for i in 0..n{events.push((0,i,a));}
        events.extend([list,list,see,(0,0,b),list,see,(1,n-1,b),list,(0,n-1,a),list]);
        let expected=(n*(n-1)/2) as usize;
        for limit in [None,Some(0),Some(expected.saturating_sub(1)),Some(expected),Some(usize::MAX)]{
            trace(limit,false,&events);
        }
    }
    for stale in [false,true]{
        let mut events=vec![(0,23,b),(0,0,a),(0,1,b),(0,2,b),(0,3,a),list];
        events.extend([(0,1,a),(0,2,a),list,(1,2,a),(1,0,b),(1,3,b),list,(0,0,b),see,list]);
        trace(None,stale,&events);
    }
    // Keep the sparse list live while two fresh ids enter the same leaf
    // neighbourhood. The lower moved id must emit their pair first.
    for limit in [None,Some(0),Some(1),Some(2),Some(3)]{
        trace(limit,false,&[(0,23,b),list,(0,7,a),(0,2,a),list,(0,2,b),list]);
        trace(limit,false,&[(0,23,a),(0,21,a),list,(0,1,a),(0,5,a),list,(1,1,a),list]);
        trace(limit,false,&[(0,23,a),list,(0,3,a),(0,7,a),(0,9,a),list]);
    }
    // A containment boundary on each axis and the next outward value.
    for axis in [V::X,V::Y,V::Z]{
        let edge=V::splat(1.05);
        let step=axis*(1.05_f32.next_up()-1.05);
        let wide=Aabb{min:-edge,max:edge};
        let bump=Aabb{min:-edge-step,max:edge};
        let more=Aabb{min:-edge,max:edge+step};
        for x in [bump,more]{
            trace(None,false,&[(0,7,a),(0,7,wide),(2,0,x),(0,7,x),see,list]);
        }
    }
    for seed in 1..=26u32{
        let mut state=seed;
        let mut draw=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state>>8};
        let mut events=vec![];
        for i in 0..24{
            let x=match seed%4{0=>i as f32,1=> -(i as f32),2=>(i%3) as f32,_=>(draw()%32) as f32-16.};
            events.push((0,i,area(x,(draw()%5) as f32,0.,1.)));
        }
        events.extend([see,list]);
        for i in 0..36{
            let op=match i%9{2|7=>1,4|6=>3,8=>2,_=>0};
            let id=draw()%24;
            let mut coord=||((draw()%41) as f32-20.)*0.25;
            let bound=area(coord(),coord(),coord(),(draw()%6) as f32*0.5);
            events.push((op,id,bound));
        }
        events.extend([see,list]);
        trace(if seed%3==0{Some((seed%7) as usize)}else{None},false,&events);
    }
    predictions();
    materials();
}
use exact_game_core::{Game,Identity,Registration,Sim,Input};
struct Scene;
impl Game for Scene{
    type Args=();
    fn registration()->Registration{register(Registration::new())}
    fn setup(w:&mut World,_:&()){initialize(w,None);}
    fn tick(_: &mut World,_:&Input,_:&()){}
}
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
fn predictions(){
    use exact_game_collide::{Collider,Shape};
    let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        for i in (0..132).chain([146usize]){
            let h=[0.125f32,0.01,1.,4.][(i/3)%4];
            let g=V::new(0.25,-9.,0.5);
            let x=(i as f32-64.)/16.;
            let mut b=Body::default();
            b.pose=Pose{translation:V::new(-0.,x,1.),rotation:Quat::from_axis_angle(V::Z,x),scale:V::ONE};
            b.rigid.motion_kind=(i%3) as u8;
            b.rigid.gravity_scale=x;
            b.mass.inv_mass=0.5;
            b.mass.inv_inertia=if i%2==0{[1.,2.,3.,0.25,0.,0.]}else{[1.,1.,1.,0.,0.,0.]};
            b.mass.local_centre=[0.125,0.25,-0.75];
            b.saved.linear=[x,-1.,0.25];
            b.saved.angular=[0.5,x,-0.125];
            b.saved.flags=((i/3)%2) as u16;
            if i%4==0{b.force.force=[-1.,0.5,x];b.force.torque=[x,0.5,-1.];}
            if i==11 || i==131{b.saved.linear[1]=f32::MAX;}
            if i==35{b.force.force[0]=f32::MAX;}
            if i==146 {b.saved.angular=[0.0;3];b.force.torque=[0.25,0.,0.];}
            let mut t=KinematicTarget::default();
            if i%3==1{
                t.active=1;
                t.pose=b.pose;
                t.pose.translation=V::new(-x,0.5,x+1.);
                t.pose.rotation=Quat::from_axis_angle(V::Y,0.25*x);
            }
            let e=w.spawn((Transform(b.pose),));
            set(w,e,b.rigid);set(w,e,b.saved);set(w,e,b.mass);set(w,e,b.force);w.insert(e,t);
            b.id=EntityKey::from_entity(e);
            let mut row=vec![9,1,0,h.to_bits()];
            v(&mut row,g);pose(&mut row,b.pose);pose(&mut row,t.pose);
            let r=b.rigid;
            row.extend([t.active,r.motion_kind as _,r.ccd_mode as _,u16::from_le_bytes(r.reserved) as _]);
            row.extend([r.gravity_scale,r.linear_damping,r.angular_damping].map(f32::to_bits));
            mass(&mut row,b.mass);
            for y in [b.force.force,b.force.torque,b.saved.linear,b.saved.angular]{row.extend(y.map(f32::to_bits));}
            row.extend([b.saved.flags as u32,b.saved.quiet_ticks as u32,b.id.index,b.id.generation]);
            let mut body=Body::read(w,e,h).unwrap();
            body.wake=i%5==0 || i==131;
            body.endpoint_moves=i%2==0;
            body.radius=if i==83 || i==128{f32::MAX}else{x.abs()+0.25};
            let c=PhysicsConfig{dt:h,slop:0.03125,..PhysicsConfig::default()};
            let present=i%7!=0;
            let (tag,radius,half,shape)=if i%4<2{
                let half=V::new(0.25,0.5,0.75);
                (2,0f32,half,Shape::Box{half})
            }else{(1,0.25,V::Y*0.5,Shape::Capsule{radius:0.25,half_height:0.5})};
            let collider=Collider{offset:V::new(1.,-0.5,x),on:(i%4) as _,touches:2,..Collider::new(shape)};
            row.extend([body.wake as _,body.endpoint_moves as _,body.radius.to_bits(),c.slop.to_bits(),present as _,tag,radius.to_bits()]);
            v(&mut row,half);v(&mut row,collider.offset);
            let parts=Geometry::from_shape(collider,None,None,b.rigid.motion_kind).unwrap();
            let placed=parts.placed(&body);
            let inputs=inputs::Inputs{mass:Some(b.mass),shape:None,pose:Some(b.pose),relative:Pose::default()};
            let proxy=Proxy{id:b.id,body,parts,placed,inputs,collider:present.then_some(collider),
                material:Material::default(),rolling:0.,core_reach:0.,bound:area(0.,0.,0.,1.)};
            let other=Proxy{collider:Some(Collider{on:2,touches:(i%5) as _,..collider}),..proxy.clone()};
            row.extend([collider.on,collider.touches,2,(i%5) as _,proxy.allows(&other) as _]);
            put(&mut row,proxy.resting_bound(c.slop));
            put(&mut row,proxy.endpoint_bound(t.pose,c.slop));
            if i==0 {
                for n in 0..=5{
                    let mut points=Vec::new();
                    for j in 0..n{
                        let a=j as f32;
                        points.push(V::new(2.*a-3.,1.-a,if j%2==0{a}else{-a}));
                    }
                    let radius:f32=if n==0{0.}else{0.25};
                    let mut words=vec![32,n,radius.to_bits()];
                    for &p in &points{v(&mut words,p);}
                    put(&mut words,crate::broadphase::bounds(&points,radius));
                    emit("point_bounds",words);
                }
                for mode in 0..8{
                    let mut probe=proxy.clone();
                    let present=mode!=1;
                    let c=Collider::new(Shape::Box{half:V::splat(0.25)});
                    probe.collider=present.then_some(c);
                    probe.parts=Geometry::from_shape(c,None,None,0).unwrap();
                    probe.body.pose=Pose::IDENTITY;
                    probe.body.rot=Quat::IDENTITY;
                    probe.body.p=V::ZERO;
                    probe.body.spin=V::ZERO;
                    probe.body.endpoint_moves=false;
                    let dx=match mode{3=>0.,4=>f32::from_bits(0x32800000),5=> -f32::from_bits(0x32800000),_=>1.};
                    let target=Pose{translation:V::X*dx,..Pose::IDENTITY};
                    probe.body.target=(mode!=0).then_some(target);
                    probe.body.prescribed_linear=if mode==2{V::X}else{V::ZERO};
                    if mode==7{probe.body.spin=V::X;}
                    probe.placed=probe.parts.placed(&probe.body);
                    let mut words=row[..60].to_vec();
                    words[0]=33;
                    words.extend([present as u32,probe.body.target.is_some() as u32,dx.to_bits(),
                        probe.body.prescribed_linear.x.to_bits(),probe.body.spin.x.to_bits(),observe_endpoint(probe) as u32]);
                    emit("endpoint_motion",words);
                }
            }
            if i==0 {
                for child in [false,true]{
                    for mode in 0..28{
                        let mut b=body;
                        let local=Pose{translation:V::new(1.,-2.,3.),rotation:Quat::from_axis_angle(V::Z,0.625),scale:V::ONE};
                        b.pose=Pose{translation:V::new(1.5,-0.375,1.),rotation:Quat::from_axis_angle(V::Y,1.25),scale:V::ONE};
                        b.p=V::new(1.25,0.5,-1.);
                        b.v=V::ZERO;
                        b.prescribed_linear=V::ZERO;
                        b.spin=V::ZERO;
                        b.endpoint_moves=false;
                        b.rigid.ccd_mode=if mode==1{0}else if mode==13{129}else{1};
                        let mut half=V::new(0.5,0.75,0.625);
                        let mut offset=V::new(1.,-0.25,0.5);
                        let rate=8388608.;
                        match mode{
                            1|2|13=>b.pose.translation.x= -2097152.25,
                            3=>b.pose.translation.y=2097152.,
                            4=>b.target=Some(Pose{translation:V::Z*2097152.25,..Pose::IDENTITY}),
                            5=>b.p.y= -134217744.,
                            6=>offset=V::X*134217744.,
                            7=>b.v.z= -rate,
                            8=>b.v.x=rate+1.,
                            9=>b.prescribed_linear.y= -rate-1.,
                            10=>b.spin.y=rate+1.,
                            11=>half.y=SWEEP_MIN_RADIUS,
                            12=>half.z=SWEEP_MIN_RADIUS*0.5,
                            14=>{b.pose.translation.z=2097153.;b.p.y=134217744.;b.spin.z=rate+1.;half.x=SWEEP_MIN_RADIUS*0.5;}
                            15=>{b.p.x=134217744.;b.v.x=rate+1.;half.x=SWEEP_MIN_RADIUS*0.5;}
                            16=>{b.v.y=rate+1.;half.x=SWEEP_MIN_RADIUS*0.5;}
                            17=>b.v.z=rate/2.,
                            18=>b.prescribed_linear.x=rate/2.+0.5,
                            19=>b.spin.x=rate/2.+0.5,
                            20=>offset=V::splat(f32::MAX),
                            21=>b.p.z= -134217744.,
                            22=>b.target=Some(Pose{translation:V::Y* -2097153.,..Pose::IDENTITY}),
                            23=>b.pose.translation.y= -2097153.,
                            24=>b.v.z= -rate-1.,
                            26=>{b.pose.translation.x=2097153.;b.target=Some(Pose::IDENTITY);}
                            27=>{b.pose.translation.z= -2097154.;b.target=Some(Pose{translation:V::Y*2097153.,..Pose::IDENTITY});}
                            _=>{}
                        }
                        b.rot=b.pose.rotation;
                        let c=PhysicsConfig{dt:if (17..=19).contains(&mode){4.}else{0.25},substeps:2,..Default::default()};
                        let shape=if mode==25{Shape::Capsule{radius:0.125,half_height:0.75}}else{Shape::Box{half}};
                        let col=Collider{offset,..Collider::new(shape)};
                        let mut parts=Geometry::from_shape(col,None,None,0).unwrap();
                        let mut words=row[..60].to_vec();
                        words[0]=34;
                        words[27]=b.target.is_some() as _;
                        words[29]=b.rigid.ccd_mode as _;
                        words.extend([child as u32,c.dt.to_bits(),c.substeps as u32,mode as u32]);
                        pose(&mut words,b.pose);
                        pose(&mut words,b.target.unwrap_or_default());
                        pose(&mut words,local);
                        for val in [b.p,b.v,b.prescribed_linear,b.spin,offset,half]{v(&mut words,val);}
                        match observe_shape(&mut b,&mut parts,child,local,c){
                            Ok((core,placed))=>{
                                words.extend([0,core.to_bits(),b.radius.to_bits()]);
                                put(&mut words,parts.bounds(0.));
                                put(&mut words,placed.bounds(0.));
                            }
                            Err(StepError::Invalid("nonfinite scalar"))=>words.push(1),
                            Err(StepError::SweepDomain{body,bound,value_bits})=>{
                                assert_eq!(body,b.id);
                                let why=match bound{
                                    SweepBound::Coordinate=>1,SweepBound::SupportCoordinate=>2,
                                    SweepBound::Rate=>3,SweepBound::SolidRadius=>4,
                                };
                                words.extend([2,why,value_bits as u32,(value_bits>>32) as u32]);
                            }
                            Err(other)=>panic!("{other:?}"),
                        }
                        emit("proxy_shape",words);
                    }
                }
            }
            let mut update=Derived::default();
            let mut gravity=Gravity3D::default();
            gravity.acceleration=[g.x,g.y,g.z];
            update.settings=Some((c,gravity));
            let id=i as u32%5;
            let mut subject=proxy.clone();
            subject.id.index=id;
            update.slots.resize(id as usize+1,None);
            update.slots[id as usize]=Some(subject);
            let wake=i%2!=0 || i%7==0;
            let mut trace=row.clone();
            trace[0]=31;
            trace.extend([id,wake as u32]);
            put(&mut trace,proxy.bound);
            trace.push(match update.update_bound(id,wake){
                Ok(())=>0,
                Err(StepError::Invalid("nonfinite scalar"))=>1,
                Err(e)=>panic!("{e:?}"),
            });
            let changed=update.get(id).unwrap();
            trace.push(changed.body.wake as u32);
            put(&mut trace,changed.bound);
            let mut leaf=None;
            update.tree.query(changed.bound,|x|{assert!(leaf.is_none());leaf=Some(x)});
            trace.push(leaf.unwrap_or(u32::MAX));
            emit("wake_bound",trace);
            match proxy.predict(c,g){
                Ok(bounds)=>{row.push(0);put(&mut row,bounds);}
                Err(StepError::Invalid("nonfinite scalar"))=>row.push(1),
                Err(e)=>panic!("{e:?}"),
            }
            emit("predict",row.clone());
            row[0]=10;
            // Give each candidate its own entity. In one third of the
            // rows it is another part of the same body.
            let mut neighbor=other.clone();
            neighbor.id.index=b.id.index+1;
            if i%3!=0{neighbor.body.id=neighbor.id;}
            if i%5==1{neighbor.bound=area(8.,1.,0.,0.5);}
            let mut index=Derived::default();
            index.settings=Some((c,Gravity3D::default()));
            index.target_only=vec![b.id.index+2,b.id.index+3];
            if i%4!=0{index.target_only.insert(0,b.id.index);}
            index.slots.resize(neighbor.id.index as usize+1,None);
            index.slots[neighbor.id.index as usize]=Some(neighbor.clone());
            row.push((i%3==0) as u32);
            put(&mut row,proxy.bound);put(&mut row,neighbor.bound);
            row.push(index.candidate(&proxy,neighbor.id.index,proxy.bound).is_some() as u32);
            row.push(index.target_only.len() as u32);row.extend(&index.target_only);
            row.push(index.held(&body) as u32);
            put(&mut row,index.cold_bound(&proxy));
            emit("candidate",row);
            if i<40 {
                let size=i%10;
                let limit=(i/10*3) as u32;
                let mut view=Derived::default();
                view.slots.resize(size,None);
                let mut data=vec![12,size as u32,limit];
                for (j,slot) in view.slots.iter_mut().enumerate(){
                    let live=(j+i)%3!=1;
                    data.push(live as u32);
                    if live {
                        let mut p=proxy.clone();
                        p.id=EntityKey{index:j as u32,generation:u32::MAX-j as u32};
                        p.body.id=p.id;
                        *slot=Some(p);
                    }
                }
                let ids:Vec<_>=view.ids().collect();
                data.extend([ids.len() as u32,slot_extent(&view,limit) as u32]);
                data.extend(ids);
                emit("slots",data);
            }
        }
    });
}

struct RollingScene;
impl Game for RollingScene{
    type Args=();
    fn registration()->Registration{register_rolling(Registration::new())}
    fn setup(w:&mut World,_:&()){initialize(w,None);}
    fn tick(_: &mut World,_:&Input,_:&()){}
}
fn materials(){
    use exact_game_collide::{Collider,Shape};
    let mut sim=Sim::new::<RollingScene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        let tiny=f32::from_bits(1);
        for (friction,restitution,arm) in [
            (0.,0.,0.),(-0.,-0.,-0.),(tiny,1.,tiny),(1.,0.25,0.5),(f32::MAX,1.,f32::MAX),
            (-tiny,1.,1.),(f32::INFINITY,0.,0.),(f32::NAN,1.,tiny),(0.,-tiny,0.),
            (0.,f32::from_bits(0x3f800001),tiny),(0.,f32::NAN,0.),
            (0.,1.,-tiny),(0.,1.,f32::INFINITY),(0.,1.,f32::NAN),
        ]{
            for present in [false,true]{
                let e=w.spawn((Transform(Pose::default()),Material{friction,restitution},RollingResistance{arm}));
                if present {w.insert(e,Collider::new(Shape::Box{half:V::ONE}));}
                for enabled in [false,true]{
                    let result=Proxy::read(w,e,e,Pose::default(),PhysicsConfig::default(),enabled);
                    let status=match result{
                        Ok(_)=>0,Err(StepError::Invalid("nonfinite scalar"))=>1,
                        Err(StepError::Invalid("material"))=>2,
                        Err(StepError::Invalid("rolling resistance on a root with no collider"))=>3,
                        Err(StepError::Invalid("rolling resistance"))=>4,
                        Err(e)=>panic!("{e:?}"),
                    };
                    emit("material",vec![11,friction.to_bits(),restitution.to_bits(),arm.to_bits(),present as _,enabled as _,status]);
                }
            }
        }
    });
}

fn incident_cases(){
    for seed in 0u32..24 {
        let key=|lo,lg,hi,hg,i,j|ManifoldKey{
            low:EntityKey{index:lo,generation:lg}, high:EntityKey{index:hi,generation:hg},
            low_subshape:i,high_subshape:j
        };
        let left=seed%3;
        let right=left+3;
        let a=key(left,0,right,4,seed,0);
        let b=key(left,0,right,4,seed,u32::MAX);
        let c=key(left,0,right,5,0,0);
        let d=key(left,1,right,0,0,0);
        let e=key(left,0,right+1,0,seed,2);
        let f=key(0,0,right,0,0,0);
        let g=key(left,0,right,4,seed+1,0);
        let edits=[(e,false),(d,true),(b,true),(c,true),(a,true),(a,true),
                   (g,true),(e,true),(f,true),(c,false),(b,false),(b,false),
                   (a,false),(d,false),(a,true),(g,false),(e,false),(f,false)];
        let mut state=Derived::default();
        let mut data=vec![13,edits.len() as u32];
        let words=|k:ManifoldKey|[k.low.index,k.low.generation,k.high.index,k.high.generation,k.low_subshape,k.high_subshape];
        for (k,live) in edits{
            let owner=if seed%2==0{k.low.index}else{k.high.index};
            let before:Vec<u32>=state.incident(owner).copied().flat_map(words).collect();
            data.extend([state.adjacent.len() as u32,owner,live as u32,before.len() as u32/6]);
            data.extend(words(k));
            data.extend(before);
            state.incidence(k,live);
            let after:Vec<u32>=state.incident(owner).copied().flat_map(words).collect();
            data.extend([state.adjacent.len() as u32,after.len() as u32/6]);
            data.extend(after);
        }
        emit("incident",data);
    }
}

fn family_cases(){
    use exact_game_collide::{Collider,Shape};
    for n in [0u32,1,2,3,4,7,8,15,16,31,32,64]{
        let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
        sim.edit(|w|{
            w.resource_mut::<Limits>().max_entity_slots=1<<20;
            let make=|| Collider::new(Shape::Box{half:V::splat(0.25)});
            let mut roots=Vec::new();
            for i in 0..2{
                let e=w.spawn((Transform(Pose{translation:V::new(i as f32,0.,0.),..Pose::IDENTITY}),make()));
                set(w,e,RigidBody3D{motion_kind:2,..Default::default()});
                set(w,e,MassProps3D{inv_mass:1.,inv_inertia:[6.,6.,6.,0.,0.,0.],..Default::default()});
                set(w,e,Velocity3D::default());
                roots.push(e);
            }
            let mut children=vec![];
            for i in 0..n {
                let child=w.spawn((Transform(Pose{translation:V::new(i as f32,0.,0.),..Pose::IDENTITY}),make()));
                w.set_parent(child,Some(roots[0])).unwrap();
                children.push(child);
            }
            let key=w.capability::<Physics3D>().key;
            let mut state=Derived::default();
            let mut dirty=Vec::new();
            let mut words=vec![14,n,roots[0].index,roots[1].index];
            words.extend(children.iter().map(|x|x.index));
            for pass in 0..2{
                if pass==1{
                    for child in children.iter().step_by(2){
                        w.set_parent(*child,Some(roots[1])).unwrap();
                    }
                }
                state.refresh(w,&key,&mut dirty,false).unwrap();
                for &root in &roots {
                    let family=state.family(root.index).collect::<Vec<_>>();
                    let copy=state.clone();
                    assert_eq!(copy.family(root.index).collect::<Vec<_>>(),family);
                    words.push(family.len() as u32);
                    words.extend(family);
                }
                words.push(state.movers.len() as u32);
                words.extend_from_slice(&state.movers);
            }
            emit("family",words);
        });
    }
}

fn owner_cases(){
    use exact_game_collide::{Collider,Shape};
    let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        for depth in [0,1,2,3,8,31] {
            for mode in 0..9 {
                let mut chain=vec![];
                let mut words=vec![15,depth+1];
                for i in 0..=depth {
                    let rigid=(i==depth && mode!=1) || (i==1 && mode==2);
                    let present=mode!=3 || i%2==1;
                    let mut local=Pose{translation:V::new(i as f32+0.25,-0.,-3.),
                        rotation:Quat::from_axis_angle(if i%2==0{V::Z}else{V::Y},0.125*(i+1) as f32),
                        ..Pose::IDENTITY};
                    if i==depth/2 {
                        match mode{
                            4=>local.translation.x=f32::INFINITY,
                            5=>local.rotation.y=f32::NAN,
                            6=>local.scale.x=2.,
                            7=>local.rotation.w=0.,
                            _=>{}
                        }
                    }
                    if mode==8 && i==depth {local.scale.z=0.;}
                    let c=Collider::new(Shape::Box{half:V::ONE});
                    let e=if present {w.spawn((Transform(local),c))} else {w.spawn((c,))};
                    if rigid {set(w,e,RigidBody3D::default());}
                    chain.push(e);
                    words.extend([e.index,rigid as u32,present as u32]);
                    pose(&mut words,local);
                }
                for link in chain.windows(2){w.set_parent(link[0],Some(link[1])).unwrap();}
                match Derived::owner(w,chain[0]){
                    Ok(Some((root,local)))=>{words.extend([1,0,root.index]);pose(&mut words,local);}
                    Ok(None)=>words.extend([2,0]),
                    Err(StepError::Invalid("nonfinite scalar"))=>words.extend([3,1]),
                    Err(StepError::Invalid("quaternion"))=>words.extend([3,2]),
                    Err(StepError::Invalid("rigid pose"))=>words.extend([3,3]),
                    Err(e)=>panic!("{e:?}"),
                }
                emit("owner",words);
            }
        }
    });
}

fn expansion_cases(){
    use exact_game_collide::{Collider,Shape};
    fn disposition(r:Result<(),StepError>)->u32{
        match r {
            Ok(())=>0,
            Err(StepError::Invalid("nonfinite scalar"))=>1,
            Err(StepError::Invalid("quaternion"))=>2,
            Err(StepError::Invalid("rigid pose"))=>3,
            Err(e)=>panic!("{e:?}"),
        }
    }
    for n in [1usize,2,4,8,16] {
        let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
        sim.edit(|w|{
            w.resource_mut::<Limits>().max_entity_slots=1<<20;
            let make=|| Collider::new(Shape::Box{half:V::splat(0.25)});
            let mut entities=Vec::new();
            for _ in 0..2{
                let e=w.spawn((Transform(Pose::IDENTITY),make()));
                set(w,e,RigidBody3D::default());
                entities.push(e);
            }
            for i in 0..n {
                let child=w.spawn((Transform(Pose::IDENTITY),make()));
                w.set_parent(child,Some(entities[i%2])).unwrap();
                entities.push(child);
            }
            let key=w.capability::<Physics3D>().key;
            let mut state=Derived::default();
            state.refresh(w,&key,&mut vec![],false).unwrap();
            let branch=w.spawn((Transform(Pose::IDENTITY),));
            w.set_parent(branch,Some(entities[1])).unwrap();
            entities.push(branch);
            w.set_parent(entities[2],Some(branch)).unwrap();
            let sub=w.spawn((Transform(Pose::IDENTITY),));
            set(w,sub,RigidBody3D::default());
            w.set_parent(sub,Some(entities[1])).unwrap();
            entities.push(sub);
            let other=w.spawn((Transform(Pose::IDENTITY),make()));
            w.set_parent(other,Some(sub)).unwrap();
            entities.push(other);
            for invalid in [Pose{scale:V::splat(0.),..Pose::IDENTITY},Pose{translation:V::splat(f32::INFINITY),..Pose::IDENTITY}]{
                let bad=w.spawn((Transform(invalid),make()));
                w.set_parent(bad,Some(entities[0])).unwrap();
                entities.push(bad);
            }
            let ids:Vec<_>=entities.iter().map(|e|e.index).collect();
            let last=ids.len()-1;
            for initial in [vec![],vec![ids[0]],vec![ids[1]],vec![ids[2]],vec![ids[2],ids[2]],vec![branch.index],vec![other.index],
                vec![ids[last-1],ids[last]],vec![ids[last],ids[last-1],ids[2]],ids[..n+2].to_vec(),ids.clone()]{
                let mut data=vec![16,entities.len() as u32,initial.len() as u32];
                data.extend_from_slice(&initial);
                for &e in &entities{
                    let saved=state.children(e.index);
                    let live:Vec<_>=w.children(e).map(|c|c.index).collect();
                    let prior=state.get(e.index).map_or(u32::MAX,|p|p.body.id.index);
                    let owner=Derived::owner(w,e);
                    let current=owner.as_ref().ok().and_then(|o|o.as_ref()).map_or(u32::MAX,|p|p.0.index);
                    data.extend([e.index,w.has::<RigidBody3D>(e) as u32,w.has::<Collider>(e) as u32,prior,current,
                        disposition(owner.map(|_|())),saved.len() as u32,live.len() as u32]);
                    data.extend_from_slice(&saved[..]);
                    data.extend(live);
                }
                let mut named=initial;
                let status=disposition(state.expand(w,&key,&mut named));
                data.extend([status,named.len() as u32]);
                data.extend(named);
                emit("expand",data);
            }
        });
    }
}

fn retry_cases(){
    use exact_game_collide::{Collider,Shape};
    fn ids(dst:&mut Vec<u32>,list:&[u32]){
        dst.push(list.len() as u32);
        dst.extend_from_slice(list);
    }
    for mask in 0..32u32 {
        let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
        sim.edit(|w|{
            w.resource_mut::<Limits>().max_entity_slots=1<<20;
            let mut entities=vec![];
            let mut words=vec![17,mask];
            for i in 0..4 {
                let e=w.spawn((Transform(Pose::IDENTITY),Collider::new(Shape::Box{half:V::ONE})));
                set(w,e,RigidBody3D{motion_kind:MotionKind::KINEMATIC,..Default::default()});
                let mut t=KinematicTarget::default();
                t.active=(mask>>i)&1;
                t.pose=Pose::IDENTITY;
                if i==3 {t.pose.rotation.w= -1.;}
                if i==2 {t.pose.translation.x=1.;}
                w.insert(e,t);
                words.extend([e.index,e.generation,t.active as u32]);
                pose(&mut words,t.pose);
                entities.push(e);
            }
            let key=w.capability::<Physics3D>().key;
            let mut state=Derived::default();
            let mut dirty=vec![];
            state.refresh(w,&key,&mut dirty,false).unwrap();
            let revision=engine::marks(w,&key).revision();
            state.accepted(revision);
            state.holds.clone_from(&entities);
            for (i,e) in entities.iter().enumerate(){
                if i==0 || mask&16!=0 && i==1 {state.retry.push(e.index);}
                if i!=3 || mask&16!=0 {state.retry_targets.push(e.index);}
            }
            ids(&mut words,&state.retry);
            ids(&mut words,&state.retry_targets);
            state.refresh(w,&key,&mut dirty,false).unwrap();
            for list in [&state.retry,&state.retry_targets,&state.target_only,&state.reread]{ids(&mut words,list);}
            words.push(state.holds.len() as u32);
            for e in &state.holds{words.extend([e.index,e.generation]);}
            state.accepted(revision);
            words.extend([state.retry.len() as u32,state.retry_targets.len() as u32]);
            emit("retry",words);
        });
    }
}

fn neighbor_cases(){
    use exact_game_collide::{Collider,Shape};
    let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        w.resource_mut::<Limits>().max_entity_slots=1<<20;
        let mut centers=vec![];
        for i in 0..12u32{
            let c=Collider{on:1<<(i%3),touches:if i%4==0{3}else{7},
                ..Collider::new(Shape::Box{half:V::splat(0.5)})};
            let e=w.spawn((Transform(Pose{translation:V::new(i as f32*0.17,0.,0.),..Pose::IDENTITY}),c));
            if i%4==3 {w.set_parent(e,Some(centers[(i-1) as usize])).unwrap();}
            else {set(w,e,RigidBody3D::default());}
            centers.push(e);
        }
        let key=w.capability::<Physics3D>().key;
        let mut index=Derived::default();
        index.refresh(w,&key,&mut vec![],false).unwrap();
        let mut refused=None;
        for &e in &centers{
            if let Err(error)=index.update_bound(e.index,false){
                refused=Some(match error{
                    StepError::Invalid("nonfinite scalar")=>1,
                    other=>panic!("{other:?}"),
                });
                break;
            }
            let Some(proxy)=index.get_mut(e.index) else {refused=Some(2);break};
            proxy.id.generation=u32::MAX-e.index;
            proxy.body.id.generation=u32::MAX-proxy.body.id.index;
        }
        let encode=|row:&mut Vec<u32>,p:&Proxy|{
            let mask=p.collider.unwrap();
            row.extend([p.id.index,p.id.generation,p.body.id.index,p.body.id.generation,mask.on,mask.touches]);
            put(row,p.bound);
        };
        for &e in &centers{
            let id=e.index;
            if let Some(status)=refused{
                for mode in 0..3{emit("neighbors",vec![18,mode,u32::MAX,status,id]);}
                continue;
            }
            let low=index.get(id).unwrap();
            let mut hits=vec![];
            index.tree.query(low.bound,|j|hits.push(j));
            for mode in 0..3 {
                let mut words=vec![18,mode,hits.len() as u32];
                encode(&mut words,low);
                for &j in &hits{encode(&mut words,index.get(j).unwrap());}
                let result=neighbor_list(&index,id,mode);
                words.push(result.len() as u32);
                for pair in result{
                    words.extend([pair.low.index,pair.low.generation,pair.high.index,pair.high.generation]);
                }
                emit("neighbors",words);
            }
        }
        cold_cases(&mut index,&centers,refused);
    });
}

// The same retained page sees a new high, a changed upper bound,
// a stale low generation and an absent high between calls.
fn cold_cases(index:&mut Derived,centers:&[Entity],refused:Option<u32>){
    for (at,e) in centers.iter().enumerate(){
        for seed in 0..2u8 {
            if let Some(status)=refused{
                emit("cold",vec![19,status,seed as u32,e.index]);
                continue;
            }
            let low=index.get(e.index).unwrap();
            let key=low.id;
            let mut hits=vec![];
            index.tree.query(index.cold_bound(low),|j|hits.push(j));
            let mut words=vec![19,seed as u32,hits.len() as u32];
            for p in std::iter::once(low).chain(hits.iter().map(|&i|index.get(i).unwrap())){
                let mask=p.collider.unwrap();
                words.extend([p.id.index,p.id.generation,p.body.id.index,p.body.id.generation,mask.on,mask.touches]);
                put(&mut words,index.cold_bound(p));
                words.push(p.placed.len() as u32);
            }
            let next=centers.get(at+1).map_or(u32::MAX,|e|e.index);
            let last=centers.last().unwrap().index;
            let mut cache=ProbeCold::default();
            let mut first=None;
            let mut ops=vec![(0,0,last),(1,0,last),(2,0,last),(0,0,e.index),(0,next,last),(0,u32::MAX,last),
                (3,0,next),(0,0,last),(3,0,last),(4,0,last),(0,0,last)];
            ops.extend(centers.iter().map(|e|(0,e.index,last)));
            words.push(ops.len() as u32);
            for (op,start,end) in ops{
                let mut request=key;
                let mut removed=None;
                match op{
                    1=>request.generation^=1,
                    2=>if let Some(i)=first{removed=index.slots[i as usize].take();},
                    3=>cache.reset(),
                    4=>index.get_mut(e.index).unwrap().id.generation^=1,
                    _=>{}
                }
                if op==4{request.generation^=1;}
                let pair=Pair{low:request,high:EntityKey{index:start,generation:u32::MAX}};
                let (mut visits,mut listed)=(0,0);
                let result=index.observe_cold(pair,EntityKey{index:end,generation:0},&mut cache,
                    seed,(&mut visits,&mut listed));
                let absent=removed.as_ref().map_or(u32::MAX,|q|q.id.index);
                words.extend([op,start,end,absent,visits as u32,listed as u32,result.is_some() as u32]);
                if let Some((pair,[m,n],following))=result{
                    if first.is_none(){first=Some(pair.high.index);}
                    words.extend([pair.low.index,pair.low.generation,pair.high.index,pair.high.generation,
                        m as u32,n as u32,following.is_some() as u32,following.unwrap_or_default()]);
                }
                if let Some(p)=removed{index.slots[absent as usize]=Some(p);}
                if op==4{index.get_mut(e.index).unwrap().id.generation^=1;}
            }
            emit("cold",words);
        }
    }
}

fn joint_cases(){
    fn input(w:&mut Vec<u32>,id:u32,row:Option<(Entity,Joint3D)>){
        if let Some((e,j))=row{
            w.extend([e.index,e.generation,1]);
            for endpoint in j.endpoints{w.extend([endpoint.index,endpoint.generation]);}
        }else{w.extend([id,0,0,0,0,0,0]);}
    }
    let key=|index,generation|EntityKey{index,generation};
    for mode in 0..3u32{
        for case in 0..16u32{
            let limit=match case{4=>7,5=>8,6=>u32::MAX,7=>0,_=>16};
            let old=if case==0{0}else{4};
            let changes=if mode==0||case==1{0}else{5};
            let make=|id:u32,slot:u32,change:bool|{
                let e=key(id,if change{77}else{45}).to_entity();
                let mut pair=[key(7,92),key(3,24)];
                if change && id==4{
                    match case{
                        2=>pair[0]=pair[1],
                        3=>pair[0]=key(3,25),
                        6=>pair[1]=key(u32::MAX,8),
                        8=>pair[0]=key(16,42),
                        9=>pair[1]=key(16,43),
                        10=>pair[1]=pair[0],
                        11=>pair[1]=key(15,44),
                        _=>{}
                    }
                }
                if change && id==6 && case==10{pair[1]=key(18,30);}
                if slot%2==0{pair.swap(0,1);}
                (e,Joint3D{endpoints:pair,rest_length:slot as f32,..Default::default()})
            };
            let before:Vec<_>=(0..old).map(|i|make(1+3*i,i,false)).collect();
            let edits:Vec<_>=[0,1,4,6,12].into_iter().take(changes).enumerate().map(|(i,id)|{
                let remove=mode==2 && (case==12 || (case>=13 && (i as u32+case)%3==0));
                (id,(!remove).then(||make(id,old+i as u32,true)))
            }).collect();
            let read=match mode{
                0=>JointRead::Unread,
                1=>JointRead::All(edits.iter().map(|r|r.1.unwrap()).collect()),
                _=>JointRead::Marked(edits.clone())
            };
            for known in [false,true]{
                let mut words=vec![20,mode,known as u32,limit,old,old+changes as u32];
                for r in &before{input(&mut words,r.0.index,Some(*r));}
                for &(id,row) in &edits{input(&mut words,id,row);}
                let mut list=before.clone();
                let mut log=vec![];
                let status=apply_probe(&read,&mut list,known,limit,|_,j,add,k|{
                    log.extend([j.rest_length as u32,add as u32,k.low.index,k.low.generation,
                        k.high.index,k.high.generation,k.low_subshape,k.high_subshape]);
                });
                let (out,extent)=match status{
                    Ok(())=>(0,0u64),
                    Err(StepError::Invalid("pair endpoints"))=>(1,0),
                    Err(StepError::Capacity{field:"max_entity_slots",required,..})=>(2,required),
                    other=>panic!("{other:?}"),
                };
                words.extend([out,extent as u32,(extent>>32) as u32,list.len() as u32,(log.len()/8) as u32]);
                words.extend(list.iter().map(|r|r.1.rest_length as u32));
                words.extend(log);
                emit("joints",words);
            }
        }
    }
}

fn marked_cases(){
    fn record(w:&mut Vec<u32>,id:u32,row:Option<(Entity,Joint3D)>){
        if let Some((e,j))=row{
            w.extend([e.index,e.generation,1]);
            for k in j.endpoints{w.extend([k.index,k.generation]);}
            for a in j.anchors{w.extend(a.map(f32::to_bits));}
            w.extend([j.rest_length,j.hertz,j.damping_ratio].map(f32::to_bits));
        }else{w.push(id);w.extend([0;15]);}
    }
    for case in 0..20u32 {
        let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
        sim.edit(|w|{
            let mut d=Derived::default();
            let mut names=vec![];
            let mut all=vec![];
            for i in 0..5u32 {
                let e=w.spawn(());
                let mut old=Joint3D{
                    endpoints:[EntityKey{index:13+i,generation:5},EntityKey{index:99-i,generation:6}],
                    anchors:[[0.,1.,2.],[3.,4.,5.]],rest_length:6.,hertz:7.,damping_ratio:8.
                };
                let mut now=old;
                let mut prior=e;
                if i==1{
                    match case{
                        1..=6=>now.anchors[((case-1)/3) as usize][((case-1)%3) as usize]+=0.5,
                        7=>now.rest_length+=0.5,
                        8=>now.hertz+=0.5,
                        9=>now.damping_ratio+=0.5,
                        10=>now.endpoints[0].generation+=1,
                        11=>now.endpoints[1].index+=1,
                        12=>prior.generation^=1,
                        13=>now.anchors[0][0]= -0.,
                        14=>{old.rest_length=f32::NAN;now.rest_length=f32::NAN;}
                        15=>now.endpoints.swap(0,1),
                        16=>now.hertz=f32::INFINITY,
                        17=>now.anchors[0][2]=f32::from_bits(1),
                        _=>{}
                    }
                }
                if i!=2 && case!=18 {d.known.push((prior,old));}
                let active=i!=3 && case!=19;
                if active{set(w,e,now);}
                names.push(e.index);
                all.push((e.index,active.then_some((e,now))));
            }
            let key=w.capability::<Physics3D>().key;
            let marks=engine::marks(w,&key);
            let order=[4,1,0,1,3,2];
            for current in [false,true]{
                d.rows_current=current;
                let mut words=vec![21,current as u32,d.known.len() as u32,order.len() as u32];
                for &r in &d.known{record(&mut words,r.0.index,Some(r));}
                for i in order{let (id,row)=all[i];record(&mut words,id,row);}
                let mut changed=vec![];
                d.changed_joints(w,&marks,order.map(|i|names[i]).into_iter(),&mut changed);
                let mut dirty=order.map(|i|names[i]).to_vec();
                d.joint_owed(w,&marks,&mut dirty);
                words.extend([changed.len() as u32,(dirty.len()-order.len()) as u32]);
                words.extend(changed);
                words.extend_from_slice(&dirty[order.len()..]);
                emit("marked",words);
            }
        });
    }
}

fn dirty_cases(){
    use exact_game_collide::{Collider,Shape};
    for case in 0..12u32{
        let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
        sim.edit(|w|{
            w.resource_mut::<Limits>().max_entity_slots=1<<20;
            let shape=||Collider::new(Shape::Box{half:V::splat(0.25)});
            let root=w.spawn((Transform(Pose::IDENTITY),shape()));
            set(w,root,RigidBody3D::default());
            let parent=w.spawn((Transform(Pose::IDENTITY),));
            let mid=w.spawn((Transform(Pose::IDENTITY),));
            let spare=w.spawn((Transform(Pose::IDENTITY),));
            let a=w.spawn((Transform(Pose::IDENTITY),shape()));
            let b=w.spawn((Transform(Pose::IDENTITY),shape()));
            let other=w.spawn((Transform(Pose::IDENTITY),));
            set(w,other,RigidBody3D::default());
            for (child,p) in [(parent,root),(mid,parent),(a,mid),(b,parent),(spare,parent)]{
                w.set_parent(child,Some(p)).unwrap();
            }
            let mut d=Derived::default();
            let key=w.capability::<Physics3D>().key;
            d.refresh(w,&key,&mut vec![],false).unwrap();
            match case{
                1=>{w.insert(parent,Transform(Pose{translation:V::ONE,..Pose::IDENTITY}));}
                2=>{if let Some(slot)=d.slots.get_mut(a.index as usize){*slot=None;}}
                3=>if let Some(p)=d.get_mut(a.index){p.id.generation^=1;},
                4=>if let Some(p)=d.get_mut(b.index){p.body.id.generation^=1;},
                5=>set(w,spare,RigidBody3D::default()),
                6=>w.set_parent(parent,Some(other)).unwrap(),
                7=>{w.insert(mid,Transform(Pose{scale:V::ZERO,..Pose::IDENTITY}));}
                8=>w.set_parent(parent,None).unwrap(),
                9=>set(w,mid,RigidBody3D::default()),
                10=>{w.insert(parent,shape());}
                11=>set(w,parent,RigidBody3D::default()),
                _=>{}
            }
            let marks=engine::marks(w,&key);
            let all=[root,parent,mid,spare,a,b,other];
            let links=[b.index,parent.index,9999];
            let poses=[mid.index,other.index,spare.index];
            let mut out=vec![123,456];
            Derived::collect_dirty(w,&marks,&links,&poses,&mut out);
            let mut data=vec![22,all.len() as u32,links.len() as u32,poses.len() as u32];
            data.extend(links);data.extend(poses);
            for e in all{
                let ids:Vec<_>=w.children(e).map(|c|c.index).collect();
                data.extend([e.index,ids.len() as u32]);
                data.extend(ids);
            }
            data.push(out.len() as u32);
            data.extend_from_slice(&out);
            sort_unique(&mut out);
            data.push(out.len() as u32);
            data.extend(out);
            emit("dirty",data);
            for current in [true,false]{
                d.rows_current=current;
                for id in [parent.index,mid.index,spare.index,root.index,a.index,9999]{
                    let e=marks.entity(id);
                    let mut data=vec![23,current as u32,e.is_some() as u32,d.get(id).is_some() as u32,
                        e.is_some_and(|x|w.has::<RigidBody3D>(x)) as u32,e.is_some_and(|x|w.has::<Collider>(x)) as u32,0];
                    let mut todo:Vec<_>=e.into_iter().collect();
                    while let Some(x)=todo.pop(){
                        for c in w.children(x){
                            todo.push(c);
                            data[6]+=1;
                            data.extend([w.has::<RigidBody3D>(c) as u32,w.has::<Collider>(c) as u32]);
                            let item=d.get(c.index);
                            let now=Derived::owner(w,c).ok().flatten();
                            data.extend([item.is_some() as u32,now.is_some() as u32]);
                            let z=EntityKey{index:0,generation:0};
                            for k in [EntityKey::from_entity(c),item.map_or(z,|p|p.id),
                                now.map_or(z,|r|EntityKey::from_entity(r.0)),item.map_or(z,|p|p.body.id)]{
                                data.extend([k.index,k.generation]);
                            }
                            pose(&mut data,now.map_or(Pose::IDENTITY,|r|r.1));
                            pose(&mut data,item.map_or(Pose::IDENTITY,|p|p.inputs.relative));
                        }
                    }
                    data.push(d.unchanged_ancestor(w,&marks,id) as u32);
                    emit("ancestor",data);
                }
            }
        });
    }
}

fn population_cases(){
    use exact_game_collide::{Collider,Shape};
    let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        for i in 0..96u32 {
            let child=i&1!=0;
            let collider=i&2!=0;
            let repair=(i/4)%3==1;
            let rebuild=(i/4)%3==2;
            let ccd=((i/12)%2)|((i/24)%2)<<7;
            let motion=if i%7==0{0}else{1};
            let root=w.spawn((Transform(Pose::IDENTITY),));
            set(w,root,RigidBody3D{motion_kind:motion,ccd_mode:ccd as u8,..Default::default()});
            let mut t=KinematicTarget::default();
            t.pose=Pose::IDENTITY;
            if motion==1 && i%5!=0{t.active=1;}
            if i%11==0{t.pose.translation.y=1.;}
            w.insert(root,t);
            let e=if child{w.spawn((Transform(Pose::IDENTITY),))}else{root};
            if collider{w.insert(e,Collider::new(Shape::Box{half:V::ONE}));}
            let mut p=Proxy::read(w,e,root,Pose::IDENTITY,PhysicsConfig::default(),false).unwrap();
            p.body.endpoint_moves=i%4==3;
            let sentinel=area(17.,0.,0.,1.);
            p.bound=sentinel;
            let mut state=Derived::default();
            state.bodies=5;
            state.colliders=6;
            state.swept_colliders=4;
            if i<48{state.target_only.push(root.index);}
            let mut saved=p.id;
            if i%3==1{saved.generation^=1;}
            let prior=(i%3!=0).then_some(saved);
            if let Some(old)=prior{state.collider_keys.insert(old,());}
            let mut words=vec![24,p.id.index,p.id.generation,p.body.id.index,p.body.id.generation,
                saved.index,saved.generation,prior.is_some() as u32,collider as u32,ccd,motion as u32,t.active,
                p.body.target.is_some() as u32,p.body.awake() as u32,p.body.endpoint_moves as u32,
                repair as u32,rebuild as u32,state.held(&p.body) as u32];
            state.install_proxy(w,&mut p,prior,repair,rebuild,0.001);
            let child_list=state.children(root.index);
            words.extend([state.bodies as u32,state.colliders as u32,state.swept_colliders as u32,
                child_list.contains(&e.index) as u32,state.collider_keys.get(&saved).is_some() as u32,
                state.collider_keys.get(&p.id).is_some() as u32,p.body.wake as u32,
                state.holds.contains(&root) as u32,(p.bound.min.x!=sentinel.min.x) as u32,
                state.movers.contains(&e.index) as u32,state.check_support().contains(&root.index) as u32]);
            state.retire_proxy(&p,e.index);
            words.extend([state.bodies as u32,state.colliders as u32,state.swept_colliders as u32,
                state.children(root.index).contains(&e.index) as u32]);
            emit("population",words);
        }
    });
}

fn repair_cases(){
    use exact_game_collide::{Collider,Shape};
    fn wide(w:&mut Vec<u32>,x:u64){w.extend([x as u32,(x>>32) as u32]);}
    fn ids(w:&mut Vec<u32>,list:&[u32]){
        w.push(list.len() as u32);
        w.extend_from_slice(list);
    }
    fn holds(w:&mut Vec<u32>,list:&[Entity]){
        w.push(list.len() as u32);
        for e in list{w.extend([e.index,e.generation]);}
    }
    let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        w.resource_mut::<Limits>().max_entity_slots=1<<20;
        let root=w.spawn((Transform(Pose::IDENTITY),));
        set(w,root,RigidBody3D::default());
        let make=||Collider::new(Shape::Box{half:V::ONE});
        let child=w.spawn((Transform(Pose::IDENTITY),make()));
        w.set_parent(child,Some(root)).unwrap();
        let other=w.spawn((Transform(Pose::IDENTITY),make()));
        set(w,other,RigidBody3D::default());
        let key=w.capability::<Physics3D>().key;
        let mut saved=Derived::default();
        saved.refresh(w,&key,&mut vec![],false).unwrap();
        let revision=engine::marks(w,&key).revision();
        let lone=w.spawn(());
        w.insert(lone,ShapeRef::default());
        w.insert(child,ShapeRef::default());
        let digest=engine::resource_digest::<Shapes3D>(w,&key);
        let c=*w.resource::<PhysicsConfig>();
        let g=*w.resource::<Gravity3D>();
        for i in 0..64u32{
            let mut d=saved.clone();
            let repair=i&1!=0;
            let rebuild=i&2!=0;
            if !rebuild{d.accepted(revision);}
            let mut prior=c;
            if i&4!=0{prior.slop+=0.25;}
            if i&8!=0{prior.dt*=2.;}
            d.settings=(i%7!=0).then_some((prior,g));
            d.shape_digest=if i&16!=0{digest^1}else{digest};
            let accepted=(i%3!=0).then_some(if i&32!=0{digest^(1u64<<48)}else{digest});
            w.resource_mut::<SolverDiagnostics>().accepted_shape_table=accepted;
            d.movers=vec![other.index,other.index];
            let mut alternate=root;
            alternate.generation^=1;
            d.holds=vec![other,root,other,child,alternate,root];
            let mut old=vec![77,77,88];
            let mut data=vec![25,repair as u32,rebuild as u32,d.settings.is_some() as u32,accepted.is_some() as u32];
            wide(&mut data,d.shape_digest);wide(&mut data,digest);wide(&mut data,accepted.unwrap_or_default());
            data.extend([prior.slop,c.slop,prior.dt,c.dt].map(f32::to_bits));
            let mut shapes=vec![];
            w.query::<&ShapeRef>().for_each_entity(|e,_|{
                let p=d.get(e.index);
                shapes.extend([e.index,p.map_or(0,|p|p.body.id.index),p.is_some() as u32]);
            });
            data.push((shapes.len()/3) as u32);
            data.extend(shapes);
            let marked:Vec<_>=engine::marks(w,&key).marked_entities(revision).map(|x|x.0).collect();
            for list in [&old,&marked,&d.ids().collect::<Vec<_>>(),&d.movers]{ids(&mut data,list);}
            let refresh=d.repair_set(w,&key,&mut old,repair);
            data.extend([refresh as u32,d.shape_changed as u32]);
            wide(&mut data,d.shape_digest);
            ids(&mut data,&old);
            holds(&mut data,&d.holds);
            d.sort_holds();
            holds(&mut data,&d.holds);
            emit("repair",data);
        }
    });
}

fn support_cases(){
    use exact_game_collide::{Collider,Shape};
    let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        w.resource_mut::<Limits>().max_entity_slots=64;
        let root=w.spawn((Transform(Pose::IDENTITY),));
        let make=||Collider::new(Shape::Box{half:V::ONE});
        let left=w.spawn((Transform(Pose::IDENTITY),make()));
        let right=w.spawn((Transform(Pose::IDENTITY),make()));
        let other=w.spawn((Transform(Pose::IDENTITY),make()));
        for child in [left,right]{w.set_parent(child,Some(root)).unwrap();}
        for e in [root,other]{set(w,e,RigidBody3D{motion_kind:1,..Default::default()});}
        let key=w.capability::<Physics3D>().key;
        let mut saved=Derived::default();
        saved.refresh(w,&key,&mut vec![],false).unwrap();
        saved.incidence(ManifoldKey{low:EntityKey::from_entity(left),high:EntityKey{index:8,generation:4},
            low_subshape:5,high_subshape:6},true);
        for i in 0..64u32{
            let mut d=saved.clone();
            let repair=i&1!=0;
            let rebuild=i&2!=0;
            let mut command=root;
            if i&4!=0{command.generation^=1;}
            if i&8==0{d.target_only.push(root.index);}
            if i&16!=0{d.target_only.push(other.index);}
            d.holds=vec![command,other];
            let support=if i&32==0{root}else{other};
            if d.get(support.index).is_some(){d.seed_walk(&[support.index,support.index]);}
            let mut old=vec![root.index,left.index,right.index,other.index,8,10];
            let mut data=vec![26,repair as u32,rebuild as u32,command.index,command.generation,
                other.index,other.generation,support.index];
            for &id in &old{
                let p=d.get(id);
                data.extend([id,p.map_or(0,|q|q.body.id.index),p.map_or(0,|q|q.body.id.generation),
                    p.is_some() as u32,d.incident(id).next().is_some() as u32,p.is_some_and(|q|d.held(&q.body)) as u32]);
            }
            d.wake_support();
            for &id in &old[..4]{data.push(d.get(id).map_or(2,|p|p.body.endpoint_moves as u32));}
            d.retain_support(&mut old,repair,rebuild);
            data.push(old.len() as u32);
            data.extend(old);
            emit("support",data);
        }
    });
}

fn indexed_cases(){
    use exact_game_collide::{Collider,Shape};
    fn compare<T:BroadInput>(p:&Proxy,now:Option<T>){
        let prior=T::stored(p);
        let mut data=vec![27,p.id.index,p.id.generation,p.body.id.index,p.body.id.generation,T::KIND];
        pose(&mut data,p.body.pose);
        for column in [now,prior]{
            let words=column.map(T::cells).unwrap_or_default();
            data.push(words.len() as u32);
            data.extend(words);
        }
        data.push(Derived::input_value(p,now) as u32);
        emit("indexed",data);
    }
    let mut sim=Sim::new::<RollingScene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        let e=w.spawn((Transform(Pose::IDENTITY),));
        set(w,e,RigidBody3D::default());
        let part=w.spawn((Transform(Pose::IDENTITY),));
        let key=w.capability::<Physics3D>().key;
        for id in [e,part]{
            let mut p=Proxy::read(w,id,e,Pose::IDENTITY,PhysicsConfig::default(),true).unwrap();
            let mut t=Pose::IDENTITY;
            t.rotation.w= -1.;
            p.inputs.pose=Some(t);
            compare(&p,None::<Transform>);
            compare(&p,Some(Transform(t)));
            compare(&p,Some(Transform(Pose::IDENTITY)));
            t.translation.z=1.;
            compare(&p,Some(Transform(t)));
            t.rotation.w=1.;
            t.translation.z=0.;
            t.scale.x=2.;
            compare(&p,Some(Transform(t)));
            t.scale.x=1.;
            t.rotation.x=1.;
            compare(&p,Some(Transform(t)));
            p.inputs.pose=None;
            compare(&p,None::<Transform>);
            compare(&p,Some(Transform(t)));
            for value in [0.,-0.,0.75,f32::NAN]{
                let mut v=Velocity3D::default();
                v.angular[1]=value;
                compare(&p,Some(v));
                let mut f=Forces3D::default();
                f.torque[2]=value;
                compare(&p,Some(f));
                compare(&p,Some(RigidBody3D{angular_damping:value,..Default::default()}));
                compare(&p,Some(Material{friction:value,restitution:0.}));
                compare(&p,Some(RollingResistance{arm:value}));
            }
            p.body.saved.quiet_ticks=13;
            compare(&p,Some(p.body.saved));
            compare(&p,None::<Velocity3D>);
            compare(&p,None::<RigidBody3D>);
            compare(&p,None::<Forces3D>);
            compare(&p,None::<RollingResistance>);
            compare(&p,None::<Material>);
            let mut m=MassProps3D::default();
            compare(&p,None::<MassProps3D>);
            compare(&p,Some(m));
            p.inputs.mass=Some(m);
            compare(&p,Some(m));
            compare(&p,None::<MassProps3D>);
            m.inv_inertia[5]=0.25;
            compare(&p,Some(m));
            let mut shape=ShapeRef{table_kind:1,ordinal:u32::MAX};
            compare(&p,None::<ShapeRef>);
            compare(&p,Some(shape));
            p.inputs.shape=Some(shape);
            compare(&p,Some(shape));
            compare(&p,None::<ShapeRef>);
            shape.ordinal=0;
            compare(&p,Some(shape));
            compare(&p,None::<Collider>);
            for shape in [Shape::Sphere{radius:1.},Shape::Capsule{radius:1.,half_height:0.},
                Shape::Box{half:V::new(1.,0.,0.)}]{
                let mut c=Collider::new(shape);
                compare(&p,Some(c));
                p.collider=Some(c);
                compare(&p,Some(c));
                compare(&p,None::<Collider>);
                c.sensor=true;
                compare(&p,Some(c));
                c.sensor=false;
                c.touches=0;
                compare(&p,Some(c));
                c.touches=u32::MAX;
                c.on=0;
                compare(&p,Some(c));
                c.on=1;
                c.offset.x=1.;
                compare(&p,Some(c));
                c.offset.x=0.;
                c.offset.z=f32::NAN;
                compare(&p,Some(c));
            }
            let marks=engine::marks(w,&key);
            for i in 0..16u32{
                let mut d=Derived::default();
                d.rows_current=i&1!=0;
                let mut item=p.clone();
                if i&2!=0{item.id.generation^=1;}
                let slot=if i&4==0{id.index}else{12};
                let present=i&8==0;
                let live=marks.entity(slot);
                let prior=item.id;
                d.slots.resize_with(13,Default::default);
                if present{d.slots[slot as usize]=Some(item);}
                let same=d.unchanged::<Material>(w,&marks,slot);
                emit("unchanged",vec![28,d.rows_current as u32,present as u32,live.is_some() as u32,
                    prior.index,prior.generation,live.map_or(0,|e|e.index),live.map_or(0,|e|e.generation),same as u32]);
            }
        }
    });
}

fn selection_cases(){
    use exact_game_collide::{Collider,Shape};
    fn ids(data:&mut Vec<u32>,src:&[u32]){
        data.push(src.len() as u32);
        data.extend_from_slice(src);
    }
    let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        w.resource_mut::<Limits>().max_entity_slots=128;
        let root=w.spawn((Transform(Pose::IDENTITY),));
        let make=||Collider::new(Shape::Sphere{radius:1.});
        let both=w.spawn((Transform(Pose::IDENTITY),make()));
        let shape=w.spawn((Transform(Pose::IDENTITY),make()));
        let entry=w.spawn((Transform(Pose::IDENTITY),));
        for e in [root,both]{set(w,e,RigidBody3D::default());}
        for e in [shape,entry]{w.insert(e,ShapeRef::default());}
        let key=w.capability::<Physics3D>().key;
        let digest=engine::resource_digest::<Shapes3D>(w,&key);
        let marks=engine::marks(w,&key);
        let mut rigid=vec![];
        let mut colliders=vec![];
        let mut shapes=vec![];
        w.query::<&RigidBody3D>().for_each_entity(|e,_|rigid.push(e.index));
        w.query::<&Collider>().for_each_entity(|e,_|colliders.push(e.index));
        w.query::<&ShapeRef>().for_each_entity(|e,_|shapes.push(e.index));
        for i in 0..32u32{
            let accepted=i&1!=0;
            let current=i&2!=0;
            let rebuild=i&4!=0;
            let mut d=Derived::default();
            if accepted{d.accepted(marks.revision());}
            d.shape_digest=if i&8!=0{digest^(1u64<<44)}else{digest};
            d.retry=vec![77,77,root.index];
            d.retry_targets=vec![88,88,root.index];
            if i&16!=0{d.retry.clear();d.retry_targets.clear();}
            let mut data=vec![29,accepted as u32,current as u32,rebuild as u32,
                digest as u32,(digest>>32) as u32,d.shape_digest as u32,(d.shape_digest>>32) as u32];
            for list in [&rigid,&colliders,&shapes,&d.retry,&d.retry_targets]{ids(&mut data,list);}
            let mut old=vec![];
            d.select_rows(w,&key,current,rebuild,&mut old).unwrap();
            ids(&mut data,&old);
            for slot in [root.index,both.index,shape.index,entry.index,99]{
                let e=marks.entity(slot);
                data.extend([e.is_some() as u32,e.is_some_and(|x|w.has::<RigidBody3D>(x)) as u32,
                    e.is_some_and(|x|w.has::<Collider>(x)) as u32,
                    Derived::live_proxy(w,&marks,slot).is_some() as u32]);
            }
            emit("selection",data);
        }
    });
}

fn saved_cases(){
    let entity=|index,generation|EntityKey{index,generation};
    let pair=|i,j|Pair{low:entity(i,1),high:entity(j,2)};
    let key=|p:Pair,x,y|ManifoldKey{low:p.low,high:p.high,low_subshape:x,high_subshape:y};
    for i in 0..96u32{
        let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
        sim.edit(|w|{
            let before=i&1!=0;
            let reduced=i&2!=0;
            let mut limits=*w.resource::<Limits>();
            limits.max_entity_slots=if i&4==0{16}else{8};
            let m=ManifoldMeta3D::default();
            let retained=pair(2,if i&8==0{6}else{10});
            w.resource_mut::<TouchingSet>().0.insert(retained,());
            w.resource_mut::<TouchingSet>().0.insert(pair(3,4),());
            w.resource_mut::<ManifoldMetas3D>().0.insert(key(pair(1,5),7,8),m);
            w.resource_mut::<ManifoldMetas3D>().0.insert(key(pair(1,7),2,1),m);
            w.resource_mut::<BaselineTouchingSet>().0.insert(pair(1,2),());
            let old=before.then(||SavedProbe::capture(w,&w.resource::<ManifoldMetas3D>().0));
            let loan=before.then(||SavedView::capture(w,&w.resource::<ManifoldMetas3D>().0));
            w.resource_mut::<TouchingSet>().0.remove(&pair(3,4));
            w.resource_mut::<ManifoldMetas3D>().0.remove(&key(pair(1,7),2,1));
            let mut changed=m;
            changed.normal[1]=1.;
            w.resource_mut::<ManifoldMetas3D>().0.insert(key(pair(1,5),7,8),changed);
            w.resource_mut::<TouchingSet>().0.insert(pair(1,3),());
            w.resource_mut::<ManifoldMetas3D>().0.insert(key(pair(2,5),13,14),m);
            let invalid=Pair{low:entity(5,7),high:entity(5,2)};
            let huge=pair(1,u32::MAX);
            match i/16{
                0=>{},
                1=>{w.resource_mut::<TouchingSet>().0.insert(invalid,());},
                2=>{w.resource_mut::<ManifoldMetas3D>().0.insert(key(huge,1,9),m);},
                3=>{w.resource_mut::<BaselineTouchingSet>().0.insert(invalid,());},
                4=>{w.resource_mut::<BaselineTouchingSet>().0.insert(huge,());},
                _=>{w.resource_mut::<ManifoldMetas3D>().0.insert(key(pair(4,4),19,29),m);},
            }
            let current=SavedProbe::capture(w,&w.resource::<ManifoldMetas3D>().0);
            let view=SavedView::capture(w,&w.resource::<ManifoldMetas3D>().0);
            let scan=if !before{1}else if reduced{3}else{2};
            let inputs=view.borrow_rows(loan.as_ref(),scan);
            let mut data=vec![30,before as u32,reduced as u32,limits.max_entity_slots,scan,inputs.len() as u32];
            for row in inputs{data.extend(row);}
            let mut events=vec![];
            let result=current.refresh(old.as_ref(),limits,reduced,|k,live|{
                events.extend([k.low.index,k.low.generation,k.high.index,k.high.generation,k.low_subshape,k.high_subshape,live as u32]);
            });
            let (status,n)=match result{
                Ok(())=>(0,0),
                Err(StepError::Invalid("saved pair endpoints"))=>(1,0),
                Err(StepError::Capacity{field:"max_entity_slots",required,limit})=>{
                    assert_eq!(limit,limits.max_entity_slots as u64);
                    (2,required)
                }
                other=>panic!("unexpected saved result {other:?}"),
            };
            data.extend([status,n as u32,(n>>32) as u32,(events.len()/7) as u32]);
            data.extend(events);
            emit("saved",data);
        });
    }
}

fn revision_cases(){
    fn stamp(data:&mut Vec<u32>,state:&Derived){
        data.push(state.rows_current as u32);
        for r in [state.since,state.classified]{
            let value=r.unwrap_or_default().0;
            data.extend([r.is_some() as u32,value as u32,(value>>32) as u32]);
        }
        for list in [&state.retry,&state.retry_targets]{
            data.push(list.len() as u32);
            data.extend_from_slice(list);
        }
    }
    for bits in 0..64{
        let mut state=Derived::default();
        state.since=(bits&1!=0).then_some(Revision(0));
        state.classified=(bits&2!=0).then_some(Revision(0x123456789));
        state.rows_current=bits&4!=0;
        state.retry=vec![u32::MAX,1,8];
        state.retry_targets=vec![0,42];
        let old=if bits&8!=0{vec![4,1,1,u32::MAX]}else{vec![]};
        let targets=if bits&16!=0{vec![9,2,0]}else{vec![]};
        let revision=Revision(if bits&32==0{u64::MAX}else{0});
        let mut data=vec![35,revision.0 as u32,(revision.0>>32) as u32];
        stamp(&mut data,&state);
        for list in [&old,&targets]{
            data.push(list.len() as u32);
            data.extend_from_slice(list);
        }
        observe_classification(&mut state,revision,&old,&targets);
        stamp(&mut data,&state);
        state.accepted(revision);
        stamp(&mut data,&state);
        emit("read_revision",data);
    }
}

fn collider_cases(){
    fn request(w:&mut Vec<u32>,change:u32,key:EntityKey,set:&mut KeyProbe){
        if change==1{set.insert(key,());}
        if change==2{set.remove(&key);}
        w.extend([change,key.index,key.generation,set.get(&key).is_some() as u32]);
        let next=observe_lower(set,key);
        let item=next.unwrap_or(EntityKey{index:0,generation:0});
        w.extend([next.is_some() as u32,item.index,item.generation]);
    }
    for seed in 0..12u32{
        let mut data=vec![36,0];
        let mut set=KeyProbe::default();
        let key=|i:u32|EntityKey{index:i/3,generation:[0,u32::MAX,10+seed][(i%3) as usize]};
        request(&mut data,0,key(0),&mut set);
        for i in 0..96{request(&mut data,1,key((37*i+seed)%96),&mut set);}
        for i in [0,1,2,30,32,92,95]{request(&mut data,1,key(i),&mut set);}
        let max=EntityKey{index:u32::MAX,generation:u32::MAX};
        request(&mut data,1,max,&mut set);
        let mut fork=set.clone();
        request(&mut data,3,max,&mut fork);
        for i in 0..96{
            request(&mut data,2,key((i*29+seed)%96),&mut fork);
            if i%8==0{request(&mut data,2,key((i*29+seed)%96),&mut fork);}
        }
        request(&mut data,0,key(0),&mut fork);
        request(&mut data,2,max,&mut fork);
        request(&mut data,0,max,&mut fork);
        drop(fork);
        request(&mut data,4,max,&mut set);
        for i in 0..96{request(&mut data,0,key(i),&mut set);}
        for i in 0..48{request(&mut data,2,key(i*2),&mut set);}
        for i in 0..48{request(&mut data,0,key(i*2),&mut set);}
        data[1]=((data.len()-2)/7) as u32;
        emit("collider_keys",data);
    }
}
