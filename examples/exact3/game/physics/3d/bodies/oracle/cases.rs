use super::*;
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
fn input(w:&mut World,b:Body,t:KinematicTarget,h:f32,missing:bool,parent:bool){
    columns(w,b,t,h,missing,parent,0)
}
fn columns(w:&mut World,mut b:Body,t:KinematicTarget,h:f32,missing:bool,parent:bool,tag:u32){
    let g=V::new(0.25,-9.,0.5);
    let e=if missing{w.spawn(())}else{w.spawn((Transform(b.pose),))};
    if parent{let p=w.spawn((Transform(Pose::default()),));w.set_parent(e,Some(p)).unwrap();}
    if tag==0 || tag&1!=0 {set(w,e,b.rigid);}
    if tag==0 || tag&2!=0 {set(w,e,b.saved);}
    if tag==0 || tag&4!=0 {set(w,e,b.force);}
    if tag==0 || tag&8!=0 {set(w,e,b.mass);}
    if tag==0 || tag&16!=0 {w.insert(e,t);}
    b.id=EntityKey::from_entity(e);
    let mut row=vec![tag,(!missing) as _,parent as _,h.to_bits()];
    v(&mut row,g);pose(&mut row,b.pose);pose(&mut row,t.pose);
    let r=b.rigid;
    row.extend([t.active,r.motion_kind as _,r.ccd_mode as _,u16::from_le_bytes(r.reserved) as _]);
    row.extend([r.gravity_scale,r.linear_damping,r.angular_damping].map(f32::to_bits));
    mass(&mut row,b.mass);
    for x in [b.force.force,b.force.torque,b.saved.linear,b.saved.angular]{row.extend(x.map(f32::to_bits));}
    row.extend([b.saved.flags as u32,b.saved.quiet_ticks as u32,b.id.index,b.id.generation]);
    let mut b=match Body::read(w,e,h){
        Ok(b)=>b,
        Err(e)=>{row.push(reason(e));emit("refusal",row);return;}
    };
    if tag!=0{
        let r=b.rigid;
        row.extend([0,read::<RigidBody3D>(w,e).gravity_scale.to_bits(),r.motion_kind as _,r.ccd_mode as _,u16::from_le_bytes(r.reserved) as _]);
        row.extend([r.gravity_scale,r.linear_damping,r.angular_damping].map(f32::to_bits));
        for x in [b.force.force,b.force.torque,b.saved.linear,b.saved.angular]{row.extend(x.map(f32::to_bits));}
        row.extend([b.saved.flags as u32,b.saved.quiet_ticks as u32]);
        snapshot(&mut row,&b);
        emit("columns",row);
        return;
    }
    row.push(0);snapshot(&mut row,&b);
    b.accelerate(g,h);
    snapshot(&mut row,&b);
    for dt in [h*0.25,h*0.75]{
        match b.drift(dt){
            Ok(())=>{row.push(0);snapshot(&mut row,&b);}
            Err(e)=>{row.push(reason(e));emit("drift",row);return;}
        }
    }
    b.endpoint_moves=true;b.wake=true;b.radius=1.25;
    let turn=tumble::Turn::straight(b.spin);
    match b.drift_along(-h,turn){
        Ok(())=>{row.push(0);snapshot(&mut row,&b);}
        Err(e)=>{row.push(reason(e));emit("drift",row);return;}
    }
    b.sync();snapshot(&mut row,&b);
    emit("body",row);
}
pub(super) fn run(){
    let mut sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
    sim.edit(|w|{
        let mut b=Body::default();
        b.pose=Pose{translation:V::new(-0.,-1.5,2.),rotation:Quat::IDENTITY,scale:V::ONE};
        b.rigid.motion_kind=2;
        b.mass.inv_mass=0.75;
        b.mass.inv_inertia=[1.,2.,3.,0.,0.,0.];
        b.saved.linear=[-0.25,0.75,2.];b.saved.angular=[1.,0.5,-2.25];b.saved.quiet_ticks=42;
        let t=KinematicTarget{pose:b.pose,active:0};
        let h=1./60.;
        let mut submit=|b,t|input(w,b,t,h,false,false);
        for i in 0..54{
            let mut c=b;
            let mut u=t;
            let inf=f32::INFINITY;
            match i{
                0=>c.pose.translation.x=inf,1=>c.pose.rotation.w=f32::NAN,
                2=>c.pose.scale.y=inf,3=>c.pose.scale.z=0.,4=>c.pose.rotation.w=0.,
                5=>c.mass.inv_mass= -0.1,6=>c.rigid.linear_damping= -1.,7=>c.rigid.angular_damping= -0.25,
                8=>c.mass.inv_mass=inf,9=>c.rigid.linear_damping=inf,10=>c.rigid.angular_damping=inf,
                11=>c.rigid.gravity_scale=inf,
                12..=17=>c.mass.inv_inertia[i-12]=inf,
                18..=20=>c.mass.inv_inertia[i-18]= -0.1,
                21..=23=>c.mass.inv_inertia[i-18]=10.,
                24=>c.mass.inv_inertia=[1.,1.,1.,-1.,1.,1.],
                25=>c.saved.linear[0]=inf,26=>c.saved.angular[1]=inf,27=>c.force.force[2]=inf,
                28=>c.force.torque[0]=inf,29=>c.mass.local_centre[1]=inf,
                30=>c.rigid.reserved[0]=1,31=>c.rigid.reserved[1]=1,32=>c.saved.flags=2,
                33=>c.rigid.motion_kind=3,34=>c.rigid.ccd_mode=130,35=>c.mass.inv_mass=0.,
                36=>u.active=1,37=>{u.active=2;c.rigid.motion_kind=1;}
                38=>{u.active=1;c.rigid.motion_kind=1;u.pose.scale.x=0.;}
                39=>{u.active=1;c.rigid.motion_kind=1;u.pose.rotation.z=inf;}
                40=>c.pose.rotation.w=1.0001,41=>c.pose.rotation.w=1.0001f32.next_down(),
                42=>c.pose.rotation.w= -1.,43=>c.pose.rotation.w=0.9999,
                44=>c.mass.inv_inertia=[1.;6],45=>c.mass.inv_inertia=[1.,1.,0.,0.,0.,0.],
                46=>c.saved.angular=[f32::MAX,1.,0.],
                47=>c.saved.angular=[0.;3],48=>c.mass.local_centre=[-0.,0.,-0.],
                49=>c.rigid.linear_damping= -0.,50=>c.saved.flags=1,
                51=>{c.saved.flags=1;c.force.torque[0]=0.25;}
                52=>{c.saved.flags=1;c.force.force[1]= -0.125;}
                _=>{}
            }
            submit(c,u);
        }
        input(w,b,t,h,true,false);input(w,b,t,h,false,true);
        for i in 0..180{
            let mut c=b;
            let mut u=t;
            let x=(i as f32-90.)/23.;
            c.pose.rotation=Quat::from_axis_angle(V::Y,x)*Quat::from_axis_angle(V::Z,x*0.25);
            c.mass.local_centre=[0.25,x,-0.75];
            c.rigid.motion_kind=(i%3) as u8;
            c.rigid.ccd_mode=[0,1,128,129][(i/3)%4];
            c.rigid.gravity_scale=x;
            c.rigid.linear_damping=x.abs();
            c.rigid.angular_damping=0.125;
            c.saved.flags=(i%2) as u16;
            c.force.force=[x,0.2,-0.5];c.force.torque=[-0.25,x,-0.75];
            c.mass.inv_inertia=match (i/3)%7{
                0=>[0.;6],1=>[1.,0.,1.,0.,0.,0.],2=>[1.,1.,1.,0.,0.,0.],
                3=>[1.,2.,3.,0.25,0.,0.125],4=>[1.,1.,1.,1.,1.,1.],
                5=>[1.,1.,2.,1.,0.,0.],_=>[1.,1.,0.,0.5,0.,0.]};
            if i%3==1{
                u.active=1;u.pose=c.pose;
                if i%5!=0{u.pose.translation=V::new(x,0.25,x*0.25);}
                if i%7!=0{u.pose.rotation=Quat::from_axis_angle(V::X,x);}
            }
            input(w,c,u,[0.01,0.25,h][(i/12)%3],false,false);
        }
    });
    author();
    sim.edit(|w|fields(w));
    // A diagonal lock is a component mask even when squaring a
    // column or taking a cross product would lose the entire axis.
    sim.edit(|w|{
        for size in [f32::from_bits(1),1.0e-30,1.0e-15,1.0e20,f32::MAX]{
            for diagonal in [[size,0.,0.],[size,size,0.],[0.,size,size],[size,0.,size]]{
                let mut b=Body::default();
                b.pose=Pose{rotation:Quat::IDENTITY,translation:V::ZERO,scale:V::ONE};
                b.rigid.motion_kind=2;
                b.mass.inv_mass=1.;
                b.mass.inv_inertia[..3].copy_from_slice(&diagonal);
                b.saved.angular=[1.5,-0.25,0.75];
                input(w,b,KinematicTarget::default(),0.125,false,false);
            }
        }
    });
    sim.edit(|w|{
        for motion in [1,2]{
            for mask in 0..32{
                let mut b=Body::default();
                b.pose=Pose{translation:V::new(3.,-1.,2.),..Pose::IDENTITY};
                b.rigid.motion_kind=motion;
                b.rigid.gravity_scale=0.375;b.rigid.ccd_mode=1;
                b.rigid.linear_damping=0.2;b.rigid.angular_damping=0.3;
                b.mass=MassProps3D{inv_mass:0.75,local_centre:[2.,1.,3.],inv_inertia:[1.,2.,3.,0.125,0.25,-0.375]};
                b.saved=Velocity3D{linear:[1.,-2.,3.],angular:[-4.,5.,6.],flags:1,quiet_ticks:19};
                b.force=Forces3D{force:[7.,8.,9.],torque:[10.,11.,12.]};
                let t=KinematicTarget{active:1,pose:Pose{translation:V::new(5.,-4.,3.),..Pose::IDENTITY}};
                columns(w,b,t,0.125,false,false,32+mask);
            }
        }
    });
}

fn report_sym(w:&mut Vec<u32>,r:Result<Mat3Sym,StepError>){
    match r{
        Ok(s)=>{w.push(0);w.extend(s.map(f32::to_bits));}
        Err(e)=>w.push(reason(e))
    }
}
fn author(){
    use exact_game_collide::Shape;
    for i in 0..32{
        let mut m=MassProps3D{inv_mass:1.,inv_inertia:[1.,2.,4.,0.,0.,0.],..Default::default()};
        match i{
            0..=7=>for j in 0..3{if i&(1<<j)==0{m.inv_inertia[j]=0.;}},
            8..=10=>{
                m.inv_inertia[10-i]=0.;
                m.inv_inertia[i-5]=0.25;
            }
            11=>m.inv_inertia=[1.;6],
            12=>m.inv_inertia=[1.,2.,3.,0.125,0.25,-0.5],
            13=>m.inv_inertia=[1.,0.,0.,2.,0.,0.],
            14=>m.inv_inertia=[0.,1.,1.,0.,0.,2.],
            15=>m.inv_inertia=[1.,0.,1.,0.,-2.,0.],
            16..=18=>{m.inv_inertia=[0.;6];m.inv_inertia[i-16]= -1.;}
            19=>m.local_centre[1]=f32::INFINITY,
            20=>m.inv_mass=f32::NAN,
            21=>m.inv_mass=0.,
            22=>m.inv_mass= -0.5,
            23=>m.inv_inertia=[f32::MAX,f32::MAX,f32::MAX,0.,0.,0.],
            24=>m.inv_inertia=[f32::from_bits(1),1.,2.,-0.,0.,-0.],
            25=>m.inv_inertia[0]=f32::INFINITY,
            26=>m.inv_inertia[1]=f32::NAN,
            27=>m.inv_inertia=[2.,2.,2.,1.,1.,1.],
            // A nonsingular principal minor cannot justify an inverse
            // when the third coordinate is coupled to the free block.
            28=>m.inv_inertia=[1.,1.,1.,0.,0.,1.],
            29=>m.inv_inertia=[1.,1.,1.,0.,1.,0.],
            30=>m.inv_inertia=[1.,1.,1.,1.,0.,0.],
            _=>m.inv_inertia=[1.,1.,1.,0.,1.,1.],
        }
        for motion in [Motion::Static,Motion::Kinematic,Motion::Dynamic]{
            let mut row=vec![1,motion as u32];
            mass(&mut row,m);
            row.push(validate_inertia(m.inv_inertia).err().map_or(0,reason));
            row.push(authored::validate_mass(m,motion).err().map_or(0,reason));
            report_sym(&mut row,authored::inertia(m));
            report_sym(&mut row,authored::invert(m.inv_inertia));
            emit("properties",row);
        }
    }
    for spin in [V::ZERO,V::X,V::new(-0.25,1.,2.),V::splat(1e30),V::splat(1e-24),V::new(f32::NAN,0.,1.)]{
        for dt in [0.,0.01,1.,1e-30,1e24,std::f32::consts::PI,std::f32::consts::PI.next_down()]{
            let p=Pose{translation:V::new(2.,-1.,0.),rotation:Quat::from_axis_angle(V::Y,0.33),scale:V::ONE};
            let linear=V::new(-1.,2.,0.25);
            let mut row=vec![2,dt.to_bits()];pose(&mut row,p);v(&mut row,linear);v(&mut row,spin);
            match authored::integrate_prescription(p,linear,spin,dt){
                Ok(answer)=>{row.push(0);pose(&mut row,answer);}
                Err(e)=>row.push(reason(e))
            }
            emit("prescribe",row);
        }
    }
    for i in 0..12{
        let x=[1e-30,1e-15,1e-12,1e-8,0.25,0.5,1.,1.5,10.,1e8,1e12,1e25][i];
        for j in 0..10{
            let density=[0.,1.,2.,1e-25,1e25,f32::INFINITY,2.,1.,1.,0.25][j];
            let mut inputs=Vec::new();
            let mut row=vec![3,density.to_bits(),0];
            for k in 0..[1,1,3,2,3,2,0,2,3,2][j]{
                let (kind,r,h,shape)=match (i+k)%3{
                    0=>(1,x,V::ZERO,Shape::Sphere{radius:x}),
                    1=>(1,0.75*x,V::Y*x,Shape::Capsule{radius:x*0.75,half_height:x}),
                    _=>{let h=V::new(x,x*2.,x*0.5);(2,0.,h,Shape::Box{half:h})}
                };
                let mut part=BodyShape::new(shape);
                part.sensor=j==7 || j==8 && k==1;
                part.pose.translation=V::new((k as f32-1.)*x,x*0.25,x*(k as f32));
                part.pose.rotation=Quat::from_axis_angle(V::Z,k as f32*0.77);
                let (collider,reference)=part.rows();
                let g=Geometry::from_shape(collider,reference,None,2).unwrap();
                inputs.push((part,g));
                row[2]+=1;
                row.extend([kind,r.to_bits()]);
                for p in [h,V::ZERO,V::X,V::Y,V::Z]{v(&mut row,p);}
                pose(&mut row,part.pose);
                row.extend([part.sensor as u32,0,0]);
            }
            match authored::automatic_mass(&inputs,density){
                Ok(answer)=>{row.push(0);mass(&mut row,answer);}
                Err(e)=>row.push(reason(e))
            }
            emit("assembly",row);
        }
    }
}
fn fields(world:&World){
    use exact_game_collide::Shape;
    for left in [V::ZERO,V::new(-0.,1.,2.),V::new(1.,-2.,3.),V::splat(f32::INFINITY)]{
        for right in [V::ZERO,V::new(0.5,1.,-0.25),V::new(1.,-0.,0.),V::splat(f32::NAN)]{
            let mut row=vec![4];
            v(&mut row,left);v(&mut row,right);
            let ids=[EntityKey{index:5,generation:1},EntityKey{index:8,generation:3}];
            let coeff=[-0.,1.5,0.25];
            for id in ids{row.extend([id.index,id.generation]);}
            row.extend(coeff.map(f32::to_bits));
            match authored::velocity(left,right){
                Ok(answer)=>{row.push(0);v(&mut row,vec3(answer.linear));v(&mut row,vec3(answer.angular));}
                Err(e)=>row.push(reason(e))
            }
            match authored::forces(left,right){
                Ok(answer)=>{row.push(0);v(&mut row,authored::force_vector(answer));v(&mut row,authored::force_spin(answer));}
                Err(e)=>row.push(reason(e))
            }
            match authored::joint_row(ids,[left,right],coeff[0],coeff[1],coeff[2]){
                Ok(answer)=>{
                    row.push(0);
                    for id in answer.endpoints{row.extend([id.index,id.generation]);}
                    for p in answer.anchors{v(&mut row,vec3(p));}
                    row.extend([answer.rest_length,answer.hertz,answer.damping_ratio].map(f32::to_bits));
                }
                Err(e)=>row.push(reason(e))
            }
            match authored::finite_spin(right){Ok(p)=>{row.push(0);v(&mut row,p);}Err(e)=>row.push(reason(e))}
            if left.length().is_finite()&&right.length().is_finite(){
                let b=Body{inertia:[1.,2.,3.,0.125,0.25,-0.5],..Default::default()};
                v(&mut row,authored::moment(left,right));
                v(&mut row,authored::angular_response(&b,right));
            }
            emit("fields",row);
        }
    }
    for motion in [Motion::Static,Motion::Kinematic,Motion::Dynamic]{
        for kind in [0,1,2,3,255]{
            for x in [1f32,0.,-1.,f32::INFINITY]{
                let source=if kind==255{ShapeSource::Primitive(Shape::Sphere{radius:x})}
                    else{ShapeSource::Sealed(ShapeRef{table_kind:kind,ordinal:0})};
                let shape=BodyShape::new(source);
                let mut row=vec![5,motion as u32,kind,x.to_bits()];
                row.push(authored::shape_geometry(world,shape,motion).err().map_or(0,reason));
                row.push(authored::effective_mass(world,Entity{index:0,generation:0},motion).unwrap().is_some() as u32);
                emit("source",row);
            }
        }
    }
}
