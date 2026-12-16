use super::*;
fn emit(label:&str,row:Vec<u32>){
    print!("{label} ");
    for word in row {for x in word.to_le_bytes(){print!("{x:02x}");}}
    println!();
}
fn v(w:&mut Vec<u32>,p:V){w.extend([p.x,p.y,p.z].map(f32::to_bits));}
fn pose(w:&mut Vec<u32>,p:Pose){
    v(w,p.translation);
    let q=p.rotation;
    w.extend([q.x,q.y,q.z,q.w].map(f32::to_bits));
    v(w,p.scale);
}
fn frame(w:&mut Vec<u32>,g:&Geometry){
    let (tag,r,h)=match &g.kind{
        Kind::Empty=>(0,0.,V::ZERO),
        Kind::Round{radius,half}=>(1,*radius,V::new(0.,*half,0.)),
        Kind::Box(h)=>(2,0.,*h),
        Kind::Hull(_)=>(3,0.,V::ZERO),
        Kind::Mesh(_)=>(4,0.,V::ZERO),
    };
    w.extend([tag,r.to_bits()]);
    for p in [h,g.centre,g.axes[0],g.axes[1],g.axes[2]]{v(w,p);}
}
fn tables()->Shapes3D{
    let (h,m)=fixture();
    let other=ConvexHull3D::seal(vec![V::ZERO,V::X*2.,V::Y*0.5,V::Z],
        vec![vec![0,2,1],vec![0,1,3],vec![0,3,2],vec![1,2,3]]).unwrap();
    Shapes3D::seal(vec![h,other],vec![m]).unwrap()
}
fn inputs(table:&Shapes3D){
    let check=|shape:Shape,offset:V,kind:u32,id:u32,has:bool,motion:u8|{
        let (tag,r,h)=match shape{
            Shape::Box{half}=>(2,0.,half),
            Shape::Capsule{radius,half_height}=>(1,radius,V::new(0.,half_height,0.)),
            Shape::Sphere{radius}=>(1,radius,V::ZERO),
            _=>unreachable!(),
        };
        let reference=(kind!=255).then_some(ShapeRef{table_kind:kind,ordinal:id});
        let mut w=vec![0,tag,r.to_bits()];
        v(&mut w,h);v(&mut w,offset);
        w.extend([reference.is_some() as _,has as _,kind as _,id,2,1,motion as _]);
        let c=Collider{offset,..Collider::new(shape)};
        match Geometry::from_shape(c,reference,has.then_some(table),motion){
            Ok(g)=>{w.push(0);frame(&mut w,&g);}
            Err(StepError::Invalid(reason))=>w.push(match reason{
                "shape reference"=>1,"static terrain body"=>2,"nonfinite scalar"=>3,
                "box extents"=>4,"rounded primitive"=>5,_=>panic!("{reason}")
            }),
            Err(e)=>panic!("{e:?}")
        }
        emit("shape",w);
    };
    let bad=V::new(f32::NAN,1.,1.);
    check(Shape::Sphere{radius:1.},V::splat(-0.),255,0,false,0);
    for x in [0f32,-0.,f32::from_bits(1),-1.,0.5,f32::NAN,f32::INFINITY]{
        for half in [V::new(x,1.,2.),V::new(2.,x,1.),V::new(1.,2.,x)]{
            check(Shape::Box{half},V::X,255,0,false,0);
        }
        check(Shape::Sphere{radius:x},V::Z,255,0,false,0);
        for h in [x,0.,1.,f32::NAN]{
            check(Shape::Capsule{radius:x,half_height:h},V::Y,255,0,false,1);
            check(Shape::Capsule{radius:1.,half_height:h},V::Y,255,0,false,1);
        }
    }
    for kind in 0..4 {for id in [0,1,2,u32::MAX]{for motion in [0,1]{
        for has in [false,true]{check(Shape::Box{half:bad},V::Z,kind,id,has,motion);}
    }}}
    for kind in [255,1,2] {check(Shape::Sphere{radius:1.},bad,kind,0,true,0);}
}
fn raw(g:&Geometry)->Vec<u32>{
    let mut s=vec![];
    match &g.kind{
        Kind::Hull(h)=>{
            s.extend([h.vertices.len() as u32,g.face_count() as u32,0]);
            for &p in &h.vertices{v(&mut s,p);}
            s.push(0);
            for i in 0..g.face_count(){s[2]+=g.face(i).len() as u32;s.push(s[2]);}
            for i in 0..g.face_count(){s.extend(g.face(i));}
        }
        Kind::Mesh(m)=>{
            s.extend([m.vertices.len() as u32,m.triangles.len() as u32]);
            for &p in &m.vertices{v(&mut s,p);}
            s.extend(m.triangles.iter().flatten());
        }
        _=>{}
    }
    s
}
fn measure(g:Geometry,local:Pose,centre:V,n:V,scale:f32,margin:f32){
    let mut w=vec![1];
    frame(&mut w,&g);
    pose(&mut w,local);v(&mut w,centre);v(&mut w,n);
    w.extend([scale.to_bits(),margin.to_bits()]);
    let data=raw(&g);w.push(data.len() as _);w.extend(data);
    if !matches!(g.kind,Kind::Empty|Kind::Mesh(_)){
        let mut q=w.clone();q[0]=2;
        let core=g.query_core(local);
        let wide=|v:f64|[v.to_bits() as u32,(v.to_bits()>>32) as u32];
        q.push(core.vertices.len() as u32);q.extend(wide(core.radius));
        for p in core.vertices {for x in p.0{q.extend(wide(x));}}
        if g.face_count()!=0{
            let mut at=0;
            q.push(0);
            for i in 0..g.face_count(){at+=g.face(i).len() as u32;q.push(at);}
            for i in 0..g.face_count(){q.extend(g.face(i));}
            for e in g.edges(){q.extend(&e[..2]);}
        }
        emit("query",q);
    }
    let mut support=w.clone();
    support[0]=4;
    support_row(support,&g,local,centre,n,margin);
    let mut child=g.clone();
    child.attach(local);
    frame(&mut w,&child);
    let body=Body{pose:local,rot:local.rotation,..Default::default()};
    frame(&mut w,&g.placed(&body));
    let bounds=g.bounds(margin);
    v(&mut w,bounds.min);v(&mut w,bounds.max);v(&mut w,g.interior());
    let (a,b)=g.child_reach(local,centre);
    let lowest=if matches!(&g.kind,Kind::Mesh(_)){0.}else{g.lowest(n)};
    w.extend([a,b,g.turn(centre),g.reach(centre),g.sweep_slop(margin),g.solid_radius(),lowest].map(f32::to_bits));
    w.extend([g.len() as u32,g.face_count() as u32]);
    let other=Aabb{min:centre-V::ONE,max:centre+V::ONE};
    w.push(g.cluster_intersects(0,other,margin) as _);
    if let Some(m)=g.volume_moment(scale){
        w.extend([1,m.volume.to_bits()]);v(&mut w,m.centre);w.extend(m.inertia.map(f32::to_bits));
    }else{w.push(0);}
    emit("measure",w);
}
pub(super) fn run(){
    // Exercise private helpers even when their projected callers use fused K operations.
    let g=Geometry{kind:Kind::Box(V::splat(1.)),centre:V::new(2.,1.,3.),axes:[V::Y,V::Z,V::X]};
    assert_eq!(array(g.vector(V::X)),array(V::Y));
    assert_eq!(array(g.inverse_rotate(V::Y)),array(V::X));
    assert_eq!(array(g.vertex(V::X)),[2.,2.,3.]);
    let table=tables();
    inputs(&table);
    parts(&table);
    let disconnected=TriMesh3D::seal(vec![V::ZERO,V::X,V::Y,V::Z,V::Z+V::X,V::Z+V::Y],
        vec![[0,1,2],[3,4,5]]).unwrap();
    let g=Geometry{kind:Kind::Mesh(Shared::new(disconnected)),centre:V::ZERO,axes:[V::X,V::Y,V::Z]};
    let pose=Pose{translation:V::ZERO,rotation:Quat::IDENTITY,scale:V::ONE};
    for i in 0..12 {
        let x=i as f32/8.;
        let q=Quat::from_axis_angle(V::Z,x);
        let at=Pose{rotation:q,..pose};
        for kind in [Kind::Box(V::splat(0.125)),Kind::Hull(table.hulls[1].clone()),
            Kind::Round{radius:0.1,half:0.25},Kind::Round{radius:0.1,half:0.}]{
            let other=Geometry{kind,centre:V::new(x,0.5,x*0.25),axes:[V::X,V::Y,V::Z].map(|v|q.rotate(v))};
            for part in 0..2 {shadow(&g,&other,part,at);}
        }
    }
    measure(g,pose,V::ZERO,V::Z,1.,0.);
    let plane=ConvexHull3D::seal(vec![V::ZERO,V::X,V::X+V::Y,V::Y],
        vec![vec![0,1,2],vec![0,2,3],vec![3,2,1],vec![3,1,0]]).unwrap();
    let flat=Geometry{kind:Kind::Hull(Shared::new(plane)),centre:V::ZERO,axes:[V::X,V::Y,V::Z]};
    measure(flat,pose,V::ZERO,V::Z,1.,-0.);
    for axis in [V::X,V::Y,V::Z]{
        let rot=Quat::from_axis_angle(axis,0.7);
        let g=Geometry{kind:Kind::Box(V::new(1.,2.,0.5)),centre:V::new(1.,3.,5.),axes:[V::X,V::Y,V::Z].map(|v|rot.rotate(v))};
        measure(g,pose,V::ZERO,V::Z,1.,0.);
    }
    let mut state=0x31ed1033u32;
    let mut draw=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);(state as i32 as f32)/536870912.};
    let q=|a,b|Quat::from_axis_angle(V::X,a)*Quat::from_axis_angle(V::Z,b);
    for i in 0..28{
        let rot=if i%4==0{Quat::IDENTITY}else{q(draw(),draw())};
        let translation=V::new(draw(),draw(),draw());
        let local=Pose{translation,rotation:q(draw(),draw()),scale:V::new(1.,2.,0.5)};
        let centre=if i==1{V::splat(1e9)}else{V::new(draw(),draw(),draw())};
        let n=if i==0{V::ZERO}else{V::new(draw(),draw(),draw())};
        let scale=[1.,0.5,8.,1e-8,1e8][i%5];
        let margin=[-0.,0.1,1.,0.5,-1.][i%5];
        for kind in [Kind::Empty,Kind::Round{radius:0.5,half:0.},Kind::Round{radius:0.1,half:0.75},
            Kind::Box(V::new(1.,2.,0.5)),Kind::Hull(table.hulls[0].clone()),Kind::Hull(table.hulls[1].clone()),Kind::Mesh(table.meshes[0].clone())]{
            let g=Geometry{kind,centre:translation,axes:[V::X,V::Y,V::Z].map(|x|rot.rotate(x))};
            measure(g,local,centre,n,scale,margin);
        }
    }
    let pair=TriMesh3D::seal(vec![V::ZERO,V::X,V::Y,V::X+V::Y],vec![[0,1,2],[2,1,3]]).unwrap();
    let sheet=Geometry{kind:Kind::Mesh(Shared::new(pair)),centre:V::ZERO,axes:[V::X,V::Y,V::Z]};
    measure(sheet.clone(),pose,V::ZERO,V::Z,1.,0.);
    for x in [-0.05f32,0.,0.5,1.05]{
        let shape=Geometry{kind:Kind::Round{radius:0.1,half:0.1},centre:V::new(x,0.5,0.04),axes:[V::X,V::Y,V::Z]};
        shadow(&sheet,&shape,0,pose);
    }
    // The two endpoints differ by one ULP outside the left edge. Adding
    // the radius rounds the gaps together. Subtraction selects the far end.
    let tilt=f32::from_bits(0x33000000);
    let shape=Geometry{kind:Kind::Round{radius:0.125,half:0.25},centre:V::new(-0.125,0.5,0.),
        axes:[V::X-V::Y*tilt,V::Y+V::X*tilt,V::Z]};
    shadow(&sheet,&shape,0,pose);
    table_bytes(&table);
    footprint_examples(&sheet,pose);
    carrier_cases(pose);
}

fn pair_row(a:&Geometry,b:&Geometry,n:V,p:V){
    let mut w=vec![3];frame(&mut w,a);frame(&mut w,b);
    let body=Body{p,v:V::new(-2.,1.,0.25),spin:V::new(0.75,-1.,0.),..Default::default()};
    let dt=0.125f32;
    for x in [n,p,body.v,body.spin]{v(&mut w,x);}
    w.push(dt.to_bits());
    let data=if matches!(a.kind,Kind::Hull(_)){raw(a)}else if matches!(b.kind,Kind::Hull(_)){raw(b)}else{vec![]};
    w.push(data.len() as _);w.extend(data);
    let (u,t)=(a.part(0),b.part(0));
    v(&mut w,u.arm(b.centre,p,n));
    v(&mut w,u.clamp_normal(&t,n));
    let travel=u.capsule_travel(&body,dt);
    w.push(travel.is_some() as _);
    for x in travel.unwrap_or([V::ZERO;2]){v(&mut w,x);}
    v(&mut w,u.separating_axis(&t,n));
    let patch=contact(&u,&t,n,0.01,&mut GeoScratch::default());
    write_patch(&mut w,&patch);
    emit("parts",w);
}

fn parts(table:&Shapes3D){
    let shape=|kind,centre,angle|Geometry{kind,centre,axes:[V::X,V::Y,V::Z].map(|v|Quat::from_axis_angle(V::Z,angle).rotate(v))};
    let ball=Kind::Round{radius:0.5,half:0.};
    let slab=Kind::Box(V::new(1.,0.5,0.25));
    let cap=Kind::Round{radius:0.125,half:0.75};
    let kinds=[ball.clone(),cap,slab.clone(),Kind::Hull(table.hulls[1].clone())];
    for i in 0..6{
        for a in &kinds{for b in &kinds{
            let x=i as f32;
            let first=shape(a.clone(),V::ZERO,x*0.31);
            let second=shape(b.clone(),V::new(x*0.26,x*0.5,-x*0.02),x*(-0.1));
            let n=if i==0{V::ZERO}else{V::Y};
            pair_row(&first,&second,n,if i==4{V::splat(1e6)}else{V::X});
        }}
    }
    let slab_origin=shape(slab.clone(),V::ZERO,0.);
    for (other,x) in [(ball.clone(),1.),(kinds[1].clone(),2.),(slab.clone(),2.)]{
        let b=shape(other,V::X*x,0.);
        let normal=V::X*0.9999999;
        pair_row(&slab_origin,&b,normal,V::Y);
        pair_row(&b,&slab_origin,-normal,V::Y);
    }
    let threshold=1e-3f32*0.5/f32::EPSILON;
    for x in [threshold,threshold.next_up(),threshold.next_down()]{
        for (pos,axis) in [(V::X*2.,V::X),(-V::Y,-V::Y),(V::Z,V::Z),(V::X*2.+V::Y,V::X),(V::X*2.+V::Y,V::Y)]{
            let a=shape(slab.clone(),V::ZERO,0.);
            let b=shape(ball.clone(),pos,0.);
            for t in [0.999999f32,0.999999f32.next_up()]{
                pair_row(&a,&b,axis*t,V::X*x);
                pair_row(&b,&a,-axis*t,V::X*x);
            }
        }
    }
}

fn support_row(mut w:Vec<u32>,g:&Geometry,local:Pose,centre:V,n:V,margin:f32){
    use super::query_shapes::Frame;
    let body=Body{pose:local,..Default::default()};
    let offset=if margin==0.{V::ZERO}else{g.centre};
    let collider=Some(Collider{offset,..Collider::new(Shape::Sphere{radius:1.})});
    let inputs=inputs::Inputs{mass:None,pose:None,shape:None,relative:local};
    let p=Proxy{id:body.id,body,collider,material:Material::default(),rolling:0.,
        parts:g.clone(),core_reach:0.,bound:g.bounds(0.),placed:g.clone(),inputs};
    let axis=p.local_plane(&body,centre,n);
    let basis=Frame::new(g,local);
    let mut wide=|x:f64|w.extend([x.to_bits() as u32,(x.to_bits()>>32) as u32]);
    for x in axis.direction.0{wide(x);}
    wide(axis.offset);wide(axis.length);
    wide(p.authored_support(0,&body,centre,n.into()));
    wide(p.support_plane(0,&body,centre,n));
    for x in basis.place(n.into()).0{wide(x);}
    for x in basis.reach(centre.into()).0{wide(x);}
    let part=g.part(0);
    for id in [0,1,4,6,8,u32::MAX]{w.push(part.canonical(id));}
    if let Some(normal)=part.front(){
        v(&mut w,normal);
        let ball=Geometry{kind:Kind::Round{radius:0.125,half:0.},centre,axes:[V::X,V::Y,V::Z]};
        w.push(part.face_height(&ball.part(0)).to_bits());
    }
    emit("support",w);
}

fn shadow_input(g:&Geometry,shape:&Geometry,part:usize,at:Pose)->Vec<u32>{
    let mut w=vec![5];frame(&mut w,g);frame(&mut w,shape);
    pose(&mut w,at);
    let area=shape.bounds(0.01);
    v(&mut w,area.min);v(&mut w,area.max);w.push(part as u32);
    for geom in [g,shape]{let src=raw(geom);w.push(src.len() as _);w.extend(src);}
    w.push(g.part(part).covers(&shape.part(0)) as u32);
    w.push(shape.part(0).covers(&g.part(part)) as u32);
    let Kind::Mesh(m)=&g.kind else{unreachable!()};
    m.query_triangles(g,at,area,|tri|{
        for p in tri{for t in p.0{w.extend([t.to_bits() as u32,(t.to_bits()>>32) as u32]);}}
    });
    w
}
fn shadow(g:&Geometry,shape:&Geometry,part:usize,at:Pose){
    let w=shadow_input(g,shape,part,at);
    let request=w.clone();
    let last=g.part(part).front().unwrap();
    let side=shape.centre+V::Z;
    let travel=[-V::Z+V::X,-V::Z-V::Y];
    for flags in 0..2 {
        let mut row=request.clone();row[0]=6;
        let mut scratch=GeoScratch::default();
        if flags==1 {scratch.side=Some(side);scratch.capsule_travel=Some(travel);}
        row.push(flags);
        for p in [last,side,travel[0],travel[1]]{v(&mut row,p);}
        let patch=contact(&g.part(part),&shape.part(0),last,0.01,&mut scratch);
        write_patch(&mut row,&patch);
        emit("mesh_contact",row);
    }
    if part==0 && (shape.centre.x==0. || shape.centre.x==0.5 || shape.centre.x==1.05 || shape.centre.x<0.){
        for mode in [0,2,3,7,10,11]{sweep_observe(g,shape,part,&w,mode);}
    }
    emit("shadow",w);
}

fn write_patch(w:&mut Vec<u32>,patch:&Patch){
    v(w,patch.n);
    w.extend([patch.count as u32,patch.lower_bound.is_some() as u32,patch.lower_bound.unwrap_or_default().to_bits(),patch.degraded as u32]);
    let hit=|w:&mut Vec<u32>,h:Witness|{v(w,h.a);v(w,h.b);w.extend(h.feature);};
    for h in patch.points{hit(w,h);}
    let nearest=patch.nearest();
    w.push(nearest.is_some() as _);
    let (gap,h)=nearest.unwrap_or_default();w.push(gap.to_bits());hit(w,h);
}

fn table_bytes(table:&Shapes3D){
    use exact_game_data::{Writer,Reader,DecodeError};
    let out=|label:&str,mut header:Vec<u32>,bytes:&[u8]|{
        header.push(bytes.len() as _);
        for chunk in bytes.chunks(4){
            let mut block=[0;4];
            block[..chunk.len()].copy_from_slice(chunk);
            header.push(u32::from_le_bytes(block));
        }
        emit(label,header);
    };
    let mut w=Writer::new();
    Shapes3D::shape().encode(&mut w);
    out("schema",vec![7],w.as_bytes());
    for value in [Shapes3D::seal(vec![],vec![]).unwrap(),table.clone(),
        Shapes3D::seal(vec![(*table.hulls[1]).clone()],vec![(*table.meshes[0]).clone();2]).unwrap()]{
        w.clear();
        value.encode(&mut w);
        let saved=w.as_bytes();
        for step in 0..=10{
            let mut bytes=saved.to_vec();
            if step<8{bytes.truncate(step*saved.len()/8);}
            if step==9 && !bytes.is_empty(){bytes[0]=0xff;}
            if step==10 && bytes.len()>12{bytes[8..12].copy_from_slice(&f32::NAN.to_le_bytes());}
            let mut r=Reader::new(&bytes);
            let (code,at,why)=match Shapes3D::decode(&mut r){
                Ok(decoded)=>if decoded==value{(0,0,0)}else{(9,0,0)},
                Err(DecodeError::End{at})=>(1,at,0),
                Err(DecodeError::Invalid{at,what:"a count within the bytes"})=>(2,at,3),
                Err(DecodeError::Invalid{at,what:"invalid sealed topology"})=>(2,at,0x5033),
                Err(e)=>panic!("{e:?}")
            };
            out("table",vec![8,code,at as _,why,r.position() as _],&bytes);
        }
    }
}

fn sweep_observe(g:&Geometry,shape:&Geometry,part:usize,base:&[u32],mode:u32){
    use std::cell::RefCell;
    let last=if (mode&1==0)==(mode&16==0){V::Z}else{-V::Z};
    let travel=if mode&8==0{0.0}else{0.5};
    let near=0.06f32;
    let depth=0.03f32;
    let side=if mode&16!=0{shape.centre+V::Z}else{shape.centre-V::Z};
    let slop=0.001f32;
    let mut scratch=GeoScratch::default();
    if mode&4!=0{scratch.side=Some(side);}
    let mut row=base.to_vec();
    row[0]=9;
    row.extend([mode,f32::to_bits(travel)]);
    v(&mut row,last); row.push(slop.to_bits()); v(&mut row,side);
    row.extend([near.to_bits(),depth.to_bits()]);
    let ranks=RefCell::new(Vec::new());
    let mut visits=Vec::new();
    let mut a=g.part(part);
    let mut b=shape.part(0);
    if mode&1!=0{std::mem::swap(&mut a,&mut b);}
    let active=sweep_regions(&a,&b,(travel,last,slop),(mode&2!=0).then_some((near,depth)),&mut scratch,
        |n,t,eps,share|{
            let mut r=ranks.borrow_mut();
            let i=r.len()/16;
            let gap=if mode&8==0{0.01}else{(i%4) as f32*0.015};
            let time=if mode&8==0{share}else{(i%5) as f32*0.15};
            v(&mut r,n);for p in t{v(&mut r,p);}
            r.extend([eps,share,gap,time].map(f32::to_bits));
            (gap,time)
        }, |n,gap,eps,share,hit|{
            v(&mut visits,n);
            visits.extend([gap,eps,share].map(f32::to_bits));
            visits.push(hit.is_some() as u32);
            let w=hit.unwrap_or_default();
            v(&mut visits,w.a);v(&mut visits,w.b);visits.extend(w.feature);
        });
    row.push(active as u32);
    let ranks=ranks.into_inner();
    row.push((ranks.len()/16) as u32);
    row.extend(ranks);
    row.push((visits.len()/15) as u32);
    row.extend(visits);
    emit("sweep",row);
}
fn footprint_examples(sheet:&Geometry,pose:Pose){
    let tri=TriMesh3D::seal(vec![V::ZERO,V::X,V::Y],vec![[0,1,2]]).unwrap();
    let mesh=Geometry{kind:Kind::Mesh(Shared::new(tri)),centre:V::ZERO,axes:[V::X,V::Y,V::Z]};
    for g in [&mesh,sheet]{
        for p in [(-0.08,-0.08),(-0.11,0.1),(0.2,-0.12),(1.09,-0.09),(-0.085,1.09),
            (1.05,0.05),(-0.06,1.1),(1.1,-0.06),(0.5,0.5),(0.5,0.64),(0.72,0.64),(0.82,0.42)]{
            for yaw in [0.,0.4,0.9,1.5]{
                let q=Quat::from_axis_angle(V::Z,yaw);
                let axes=[V::X,V::Y,V::Z].map(|v|q.rotate(v));
                for kind in [Kind::Round{radius:0.1,half:0.},Kind::Round{radius:0.09,half:0.08},
                    Kind::Box(V::new(0.07,0.2,0.06))]{
                    let shape=Geometry{kind,centre:V::new(p.0,p.1,0.02),axes};
                    emit("footprint",shadow_input(g,&shape,0,pose));
                }
            }
        }
    }
    for half in [V::new(0.125,0.0625,0.07),V::splat(0.125)]{
        let shape=Geometry{kind:Kind::Box(half),centre:V::new(0.5,0.5,0.05),axes:mesh.axes};
        shadow(sheet,&shape,0,pose);
    }
    let ball=Geometry{kind:Kind::Round{radius:0.05,half:0.},centre:V::new(0.4,0.25,-0.2),axes:mesh.axes};
    let w=shadow_input(&mesh,&ball,0,pose);
    for mode in [8,9,24,25,28,29]{sweep_observe(&mesh,&ball,0,&w,mode);}
    for i in 1..9{
        let mut g=mesh.clone();
        let q=Quat::from_axis_angle(V::X,i as f32*0.24)*Quat::from_axis_angle(V::Y,-0.56);
        g.axes=g.axes.map(|v|q.rotate(v));
        let shape=Geometry{kind:Kind::Box(V::splat(0.2)),centre:q.rotate(V::new(0.25,0.25,0.1)),
            axes:mesh.axes.map(|v|Quat::from_axis_angle(V::Z,0.17*i as f32).rotate(v))};
        let w=shadow_input(&g,&shape,0,pose);
        sweep_observe(&g,&shape,0,&w,2);
    }
    // Far along the rotated normal, binary32 subtraction can change
    // the result of both a projected node test and a redundant axis.
    // Keep the exact rotated frames, including the smallest components.
    for bits in [
        [
            0xbd00c24a,0x3f596ce1,0x3f06e5e5,
            0xbe52d43f,0xbf057a99,0x3f53fe63,
            0x3f7a62d5,0xbda8e0cf,0x3e43d83b,
            0x3c907b52,0x3cb9274a,0x3c8c27cf,
            0xcd55a289,0x4b90172f,0xcc271955,
            0xbf7d7e62,0xbe0d00ce,0xbcbb808b,
            0x3cfd81a1,0xbec0bd1d,0x3f6d0948,
            0xbe0b618a,0x3f6a88c7,0x3ec10892,
        ],
        [
            0xbe5a5292,0x3ec061cf,0xbf66e08a,
            0x3e8527e0,0x3f695f47,0x3ea2fb7c,
            0x3f711704,0xbe2aade0,0xbe958b98,
            0x3c627a57,0x3c760b3a,0x3c62e008,
            0x4e9433c4,0xcd51d6ca,0xcdb7db33,
            0x3e884157,0x3efc1e0c,0x3f54241d,
            0xbe5fd049,0x3f5e3c86,0xbee42d52,
            0xbf705752,0xbd800b7e,0x3ead63b4,
        ]
    ]{
        let f=bits.map(f32::from_bits);
        let vec=|i:usize|V::new(f[i],f[i+1],f[i+2]);
        let mut g=mesh.clone();
        g.axes=[vec(0),vec(3),vec(6)];
        let shape=Geometry{kind:Kind::Box(vec(9)),centre:vec(12),axes:[vec(15),vec(18),vec(21)]};
        emit("footprint",shadow_input(&g,&shape,0,pose));
    }
}

// The second triangle rises from the diagonal, so crossing that edge
// enters a concave feature of the horizontal face.
fn carrier_cases(pose:Pose){
    let fold=TriMesh3D::seal(vec![V::ZERO,V::X,V::Y,V::X+V::Y+V::Z],
        vec![[0,1,2],[2,1,3]]).unwrap();
    // The horizontal input triangle is first. Keep its identity fixed even
    // when the front normal or reported part count is deliberately wrong.
    let part=fold.triangle_clusters()[0] as usize;
    let g=Geometry{kind:Kind::Mesh(Shared::new(fold)),centre:V::ZERO,axes:[V::X,V::Y,V::Z]};
    let record=|centre:V,half:f32,side:V,travel:[V;2],last:V,flags:u32|{
        let shape=Geometry{kind:Kind::Round{radius:0.125,half},centre,axes:g.axes};
        let mut row=shadow_input(&g,&shape,part,pose);
        row[0]=6;
        row.push(flags);
        let mut scratch=GeoScratch::default();
        if flags&1!=0{scratch.side=Some(side);}
        if flags==1 || flags==4{scratch.capsule_travel=Some(travel);}
        for p in [last,side,travel[0],travel[1]]{v(&mut row,p);}
        let patch=contact(&g.part(part),&shape.part(0),last,0.01,&mut scratch);
        write_patch(&mut row,&patch);
        emit("mesh_contact",row);
    };
    for z in [-0.25f32,-0.125,-0.125f32.next_down(),-0.0625,0.,0.0625]{
        for side in [V::Z,-V::Z]{
            for flags in [0,1,3]{
                record(V::new(0.25,0.25,z),0.0625,side,[V::ZERO;2],V::ZERO,flags);
            }
        }
    }
    for (x,y) in [(0.5,0.625),(0.5,0.5),(0.625,0.625),(1.5,0.5),(1.5,1.5)]{
        for z in [0.125,0.25,0.5]{
            let centre=V::new(x,y,z);
            let aim=V::new(0.125,0.125,0.125);
            let a=aim-centre+V::Y*0.125;
            let b=aim-centre-V::Y*0.125;
            for travel in [[a,b],[a,V::ZERO],[V::ZERO,b],[a*1.5,b*1.5]]{
                record(centre,0.125,V::Z,travel,V::Z,1);
            }
        }
    }
    record(V::new(-1.,0.25,0.5),0.125,V::Z,[V::new(1.125,0.125,-0.375),V::new(1.125,-0.125,-0.375)],V::Z,1);
}
