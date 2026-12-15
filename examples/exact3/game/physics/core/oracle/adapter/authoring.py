from .settings import replace
pose='''
fn pc_pose(p:Pose)->pc_abi::GMPose{
    let v=|v:exact_game_math::Vec3|pc_abi::GMV3{x:v.x,y:v.y,z:v.z};
    let q=p.rotation;
    pc_abi::GMPose{t:v(p.translation),q:pc_abi::GMQuat{x:q.x,y:q.y,z:q.z,w:q.w},s:v(p.scale)}
}
'''
def overlay(src):
    p=src/'authoring.rs'
    code=p.read_text()+'\nuse crate::pc_abi;\n'+pose+'''
fn pc_source(source:ShapeSource)->pc_abi::PcShape{
    let mut s=pc_abi::PcShape::default();
    match source{
        ShapeSource::Sealed(r)=>{s.kind=3;s.table_kind=r.table_kind;s.ordinal=r.ordinal;}
        ShapeSource::Primitive(shape)=>match shape{
            Shape::Sphere{radius}=>s.extent.x=radius,
            Shape::Capsule{radius,half_height}=>{s.kind=1;s.extent.x=radius;s.extent.y=half_height;}
            Shape::Box{half}=>{s.kind=2;s.extent=pc_abi::GMV3{x:half.x,y:half.y,z:half.z};}
            _=>unreachable!(),
        }
    }
    s
}
'''
    code=replace(code,'fn from(shape: Shape)', '''
        let s=pc_source(Self::Primitive(shape));
        let a=pc_abi::pc_shape_from(true,s.kind,s.extent,0,0).unwrap();
        pc_source_view(a)''')
    code=replace(code,'fn from(reference: ShapeRef)', '''
        pc_source_view(pc_abi::pc_shape_from(false,0,Default::default(),reference.table_kind,reference.ordinal).unwrap())''')
    code+='''
fn pc_source_view(a:pc_abi::PcShape)->ShapeSource{
    let v=a.extent;
    match a.kind{
        0=>ShapeSource::Primitive(Shape::Sphere{radius:v.x}),
        1=>ShapeSource::Primitive(Shape::Capsule{radius:v.x,half_height:v.y}),
        2=>ShapeSource::Primitive(Shape::Box{half:Vec3::new(v.x,v.y,v.z)}),
        3=>ShapeSource::Sealed(ShapeRef{table_kind:a.table_kind,ordinal:a.ordinal}),
        _=>unreachable!()
    }
}
fn pc_pose_view(p:pc_abi::GMPose)->Pose{
    let v=|r:pc_abi::GMV3|Vec3::new(r.x,r.y,r.z);
    Pose{translation:v(p.t),rotation:exact_game_math::Quat{x:p.q.x,y:p.q.y,z:p.q.z,w:p.q.w},scale:v(p.s)}
}
fn pc_defaults<V:Default,A:Default>(joint:bool)->(V,A){
    assert_eq!(pc_abi::pc_default_request(joint,0).unwrap(),1);
    let v=V::default();
    let a=match pc_abi::pc_default_request(joint,1).unwrap(){
        1|2=>A::default(),_=>unreachable!()
    };
    assert_eq!(pc_abi::pc_default_request(joint,2).unwrap(),0);
    (v,a)
}
'''
    code=replace(code,'fn pin(','''
        let key=|e:Entity|u64::from(e.index)<<32|u64::from(e.generation);
        let j=pc_abi::pc_joint_pin(key(a),key(b)).unwrap();
        let (left,right)=pc_defaults::<V,V>(true);
        Self{endpoints:[a,b],anchors:[left,right],rest_length:j.rest_length,hertz:j.hertz,damping_ratio:j.damping_ratio}''')
    code=replace(code,'fn new(source:', '''
        let source=source.into();
        let r=pc_abi::pc_body_shape_new(&pc_source(source)).unwrap();
        Self{source:pc_source_view(r.source),pose:pc_pose_view(r.pose),layers:r.layers,touches:r.touches,sensor:r.sensor}''')
    code=replace(code,'fn rows(','''
        let r=pc_abi::pc_body_shape_rows(&pc_abi::PcBodyShape{source:pc_source(self.source),pose:pc_pose(self.pose),layers:self.layers,touches:self.touches,sensor:self.sensor}).unwrap();
        let vec=|v:pc_abi::GMV3|Vec3::new(v.x,v.y,v.z);
        let shape=match r.kind{
            0=>Shape::Sphere{radius:r.extent.x},
            1=>Shape::Capsule{radius:r.extent.x,half_height:r.extent.y},
            2=>Shape::Box{half:vec(r.extent)},_=>unreachable!(),
        };
        (Collider{shape,offset:vec(r.offset),on:r.layers,touches:r.touches,sensor:r.sensor},
         r.sealed.then_some(ShapeRef{table_kind:r.table_kind,ordinal:r.ordinal}))''')
    code=replace(code,'fn new(motion:', '''
        let b=pc_abi::pc_body_new(motion as u32,&pc_pose(pose)).unwrap();
        let (linear_velocity,angular_velocity)=pc_defaults::<V,A>(false);
        Self{motion,pose:pc_pose_view(b.pose),linear_velocity,angular_velocity,sleep_allowed:b.sleep_allowed,
             gravity_scale:b.gravity_scale,linear_damping:b.linear_damping,angular_damping:b.angular_damping,swept:b.swept,
             material:Material{friction:b.friction,restitution:b.restitution},mass:BodyMass::Density(b.density)}''')
    code=replace(code,'fn ccd_mode(', 'pc_abi::pc_ccd_mode(self.swept).unwrap() as u8')
    code=replace(code,'fn distance(','''
        let key=|e:Entity|u64::from(e.index)<<32|u64::from(e.generation);
        let j=pc_abi::pc_joint_distance(key(a),key(b),rest_length).unwrap();
        let (left,right)=pc_defaults::<V,V>(true);
        Self{endpoints:[a,b],anchors:[left,right],rest_length:j.rest_length,hertz:j.hertz,damping_ratio:j.damping_ratio}''')
    p.write_text(code)
    p=src/'tier_inputs.rs'
    code=p.read_text()+pose
    code=replace(code,'fn same(','''
        let raw=p.inputs.pose;
        pc_abi::pc_same_pose(root(p),now.is_some(),raw.is_some(),&pc_pose(now.map(|v|v.0).unwrap_or_default()),&pc_pose(raw.unwrap_or_default()),&pc_pose(p.body.pose)).unwrap()''',code.index('impl Indexed for Transform'))
    code+='''
fn pc_same<T:exact_game_data::Data>(root:bool,row:u32,now:Option<T>,old:Option<T>)->bool{
    let mut a=[0;20]; let mut b=[0;20];
    let read=|obj:Option<T>,dst:&mut [u64]|obj.map_or(0,|v|{
        let bytes=exact_game_data::encode(&v);
        let result=pc_abi::pc_row_decode(row,&bytes,dst).unwrap();
        assert_eq!(result.code,0);
        result.written as usize
    });
    let n=read(now,&mut a);
    let m=read(old,&mut b);
    pc_abi::pc_same_input(root,row,&a[..n],&b[..m]).unwrap()
}
'''
    for ty,row,prior in [('Rigid',3,'Some(p.body.rigid)'),('Velocity',5,'Some(p.body.saved)'),('Forces',7,'Some(p.body.force)'),('Mass',9,'p.inputs.mass'),('ShapeRef',12,'p.inputs.shape'),('Material',11,'Some(p.material)'),('RollingResistance',32,'Some(RollingResistance{arm:p.rolling})')]:
        i=str(row)+('+u32::from(array(V::ZERO).len()==3)' if row<10 else '')
        code=replace(code,'fn same(',f'pc_same(root(p),{i},now,{prior})',code.index('impl Indexed for '+ty))
    code=replace(code,'pub fn read(','''
        let mut result=Self{mass:None,shape:None,pose:None,relative};
        let mut cursor=0;
        loop{
            let op=pc_abi::pc_input_request(cursor).unwrap();
            let entity=if op>>31==0{e}else{root};
            match op&0x7fffffff{
                0=>return result,
                1=>result.mass=w.get::<Mass>(entity).map(|row|*row),
                2=>result.shape=w.get::<ShapeRef>(entity).map(|row|*row),
                3=>result.pose=w.get::<Transform>(entity).map(|row|row.0),
                _=>unreachable!()
            }
            cursor+=1;
        }''')
    code=replace(code,'fn root(','''
        let id=|e:EntityKey|u64::from(e.index)<<32|u64::from(e.generation);
        pc_abi::pc_input_root(id(p.id),id(p.body.id)).unwrap()''')
    code=replace(code,'fn same(','''
        use exact_game_collide::Shape;
        let pack=|c:Collider|{
            let vec=|v:exact_game_math::Vec3|pc_abi::GMV3{x:v.x,y:v.y,z:v.z};
            let mut a=pc_abi::PcCollider{offset:vec(c.offset),layers:c.on,touches:c.touches,sensor:c.sensor,..Default::default()};
            match c.shape{
                Shape::Sphere{radius}=>a.extent.x=radius,
                Shape::Capsule{radius,half_height}=>{a.kind=1;a.extent.x=radius;a.extent.y=half_height;}
                Shape::Box{half}=>{a.kind=2;a.extent=vec(half);}
                _=>unreachable!()
            }
            a
        };
        pc_abi::pc_same_collider(now.is_some(),p.collider.is_some(),&now.map(pack).unwrap_or_default(),&p.collider.map(pack).unwrap_or_default()).unwrap()''',code.index('impl Indexed for Collider'))
    p.write_text(code)
    p=src/'tier_authoring.rs'
    code=p.read_text()
    code=code.replace('match code {','match pc_abi::pc_motion(code.into()).unwrap() as u8 {')
    code=code.replace('density.is_finite() && density > 0.','pc_abi::pc_density(density).unwrap()')
    code=code.replace('v.flags != 0 || v.quiet_ticks != 0','pc_abi::pc_wake(v.flags.into(),v.quiet_ticks.into()).unwrap()')
    code=code.replace('read::<Velocity>(w, root).flags & FLAG_ASLEEP != 0','pc_abi::pc_asleep(read::<Velocity>(w, root).flags.into()).unwrap()')
    for start,end,expr in [('def.material.friction.is_finite()',',\n        "body material"','pc_abi::pc_body_material(def.material.friction,def.material.restitution).unwrap()'),
                           ('def.gravity_scale.is_finite()',',\n        "body coefficients"','pc_abi::pc_body_coefficients(def.gravity_scale,def.linear_damping,def.angular_damping).unwrap()'),
                           ('[linear, angular]',',\n        "body coefficients"','pc_abi::pc_body_coefficients(0.,linear,angular).unwrap()')]:
        a=code.index(start);b=code.index(end,a)
        code=code[:a]+expr+code[b:]
    code=replace(code,'let reciprocal =','pc_abi::pc_reciprocal(inverse).unwrap()')
    code=code.replace('if shape != old {','let action=pc_abi::pc_replace_shape(shape!=old,mass!=old_mass).unwrap(); if action&1!=0 {')
    code=code.replace('if mass != old_mass {','if action&2!=0 {').replace('if shape != old || mass != old_mass {','if action&4!=0 {')
    code=code.replace('let first_target = match def.motion {','let first_target = match pc_abi::pc_initial_velocity(def.motion as u32,velocity==Velocity::default()).unwrap() {')
    code=code.replace('Motion::Kinematic if velocity != Velocity::default() =>','1 =>')
    code=code.replace('Motion::Static => {\n            valid(velocity == Velocity::default(),','2 => {\n            valid(false,')
    code=code.replace('if rigid.motion_kind == motion as u8 {',"""
    let old=rigid.motion_kind;let changes=|target,velocity,force|pc_abi::pc_set_motion(old.into(),motion as u32,target,velocity,force).unwrap();
    if changes(false,false,false)==0 {""")
    code=code.replace('if target.active != 0 {','if changes(target.active!=0,false,false)&2!=0 {')
    code=code.replace('if read::<Velocity>(w, root) != Velocity::default() {','if changes(false,read::<Velocity>(w, root)!=Velocity::default(),false)&4!=0 {')
    code=code.replace('if read::<Forces>(w, root) != Forces::default() {','if changes(false,false,read::<Forces>(w, root)!=Forces::default())&8!=0 {')
    a=code.index('    valid(',code.index('fn set_rolling_resistance('))
    b=code.index('    let mut parts',a)
    code=code[:a]+"""
    match pc_abi::pc_rolling(w.capability::<Physics>().rolling,arm,true).unwrap(){
        1=>return Err(StepError::Invalid("rolling resistance requires register_rolling")),
        2=>return Err(StepError::Invalid("nonfinite scalar")),
        3=>return Err(StepError::Invalid("rolling resistance")),
        _=>{}
    }
    let arm=check_finite(arm)?;
"""+code[b:].replace('valid(!parts.is_empty(),','valid(pc_abi::pc_rolling(true,arm,!parts.is_empty()).unwrap()==0,')
    p.write_text(code)
    p=src/'tier_kinematic.rs'
    code=p.read_text()+pose
    a=code.index('            let dt = w')
    b=code.index('            let linear',a)
    code=code[:a]+"""
            let resource=w.try_resource::<PhysicsConfig>();
            let dt=resource.as_ref().map_or(0.,|x|x.dt);
            match pc_abi::pc_kinematic_dt(resource.is_some(),dt).unwrap(){
                1=>return Err(StepError::Invalid("physics resources not set")),
                2=>return Err(StepError::Invalid("dt")),
                _=>{}
            }
"""+code[b:]
    a=code.index('        w.get::<Rigid>(entity)')
    b=code.index('        "kinematic root"',a)
    code=code[:a]+"""
        {let motion=w.get::<Rigid>(entity).map(|r|u32::from(r.motion_kind));
         let check=|parent|pc_abi::pc_kinematic_root(motion.is_some(),motion.unwrap_or_default(),parent).unwrap();
         check(false)&&check(w.parent(entity).is_some())},
"""+code[b:]
    a=code.index('    if movers.is_empty()')
    b=code.index('    let (index,',a)
    code=code[:a]+"""
    let mut result=None;
    let mut pushed=None;
    let mut cursor=0;
    loop{
        match pc_abi::pc_push_request(!movers.is_empty(),cursor).unwrap(){
            1=>w.capability_mut::<Physics>().state.2.pushes=Some(Vec::new()),
            2=>result=Some(step(w)),
            3=>pushed=w.capability_mut::<Physics>().state.2.pushes.take(),
            0=>break,_=>unreachable!()
        }
        cursor+=1;
    }
    let report=result.unwrap()?;
    if pushed.is_none(){return Ok((report,Vec::new()));}
"""+code[b:]
    code=code.replace('position(pose.0) != position(target.pose) || pose.0.rotation != target.pose.rotation','pc_abi::pc_kinematic_mover(target.active,&pc_pose(pose.0),&pc_pose(target.pose),array(V::ZERO).len()==2).unwrap()')
    code=code.replace('sort_unique(&mut movers);','''let key=|id:EntityKey|u64::from(id.index)<<32|u64::from(id.generation);
    let keys=movers.into_iter().map(key).collect::<Vec<_>>();
    let mut movers=vec![0;keys.len()];
    let count=pc_abi::pc_movers(&keys,&mut vec![0;keys.len()],&mut movers).unwrap();
    movers.truncate(count as usize);''')
    code=code[:code.index('    let mut pushes = Vec::new();')]+'''
    let mut pairs=Vec::new();
    for k in pushed.unwrap_or_default(){
        if let Some((a,b))=index.body(k.low).zip(index.body(k.high)){
            pairs.extend([key(a.body.id),key(b.body.id),u64::from(a.body.dynamic())+2*u64::from(b.body.dynamic())]);
        }
    }
    let mut rows=vec![0;pairs.len()/3*8];
    let count=pc_abi::pc_pushes(&movers,&pairs,&mut rows,&mut vec![0;pairs.len()/3*8]).unwrap();
    let pushes=rows[..count as usize*4].chunks_exact(4).map(|r|KinematicPush{
        mover:EntityKey{index:r[0],generation:r[1]},body:EntityKey{index:r[2],generation:r[3]}}).collect();
    Ok((report,pushes))
}
'''+pose
    code=replace(code,'fn put_target(','''
        let row=w.get::<KinematicTarget>(entity).map(|x|*x);
        let old=row.unwrap_or_default();
        if pc_abi::pc_target_write(row.is_some(),old.active,&pc_pose(old.pose),&pc_pose(pose)).unwrap(){
            w.insert(entity,KinematicTarget{pose,active:1});
        }''')
    p.write_text(code)
