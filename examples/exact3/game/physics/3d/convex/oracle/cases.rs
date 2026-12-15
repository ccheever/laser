use super::*;

fn emit(label: &str, v: Vec<u32>) {
    print!("{label} ");
    for x in v {
        for b in x.to_le_bytes() { print!("{b:02x}"); }
    }
    println!();
}
fn put(w: &mut Vec<u32>, v: V) { w.extend([v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]); }
fn put_patch(w:&mut Vec<u32>, p:Patch) {
    put(w,p.n);
    w.extend([p.count as u32, p.degraded as u32, p.lower_bound.is_some() as u32,
              p.lower_bound.unwrap_or(0.).to_bits()]);
    for hit in p.points {
        put(w,hit.a);
        put(w,hit.b);
        w.extend(hit.feature);
    }
}
fn capsule(centre:V, axis:V, radius:f32, half:f32) -> Geometry {
    Geometry { centre, kind:Kind::Round {radius,half}, axes:[V::X,axis,V::Z] }
}
pub(super) fn run() {
    let mut state=0x2bc3_4d86u32;
    let mut sample=||{
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state as i32 as f32)/536870912.
    };
    let mut point=||V::new(sample(),sample(),sample());
    for (a,b) in [(-1.,-2.),(-1.,1.),(1.,-1.),(0.,-1.),(-1.,0.),(0.,0.),
                  (1.,2.),(-0.,-0.),(1.,-8.),(-8.,1.)] {
        for [lo,hi] in [[0f32,1f32],[0.25,0.75],[0.5,0.5]] {
            let mut span=[lo,hi];
            rounded::clip_interval(&mut span,[a,b]);
            let mut w=vec![0];
            w.extend([lo,hi,a,b,span[0],span[1]].map(f32::to_bits));
            emit("clip",w);
        }
    }
    let z=V::ZERO;
    let mut inputs=vec![
        [z,z,z,z],[z,z,V::X,V::X],[z,V::Y,V::X,V::X],[z,V::Y,z,V::Y],
        [z,V::Y,V::X,V::X+V::Y],[V::X,-V::X,V::Y,-V::Y],
        [V::X,V::X,V::Y,-V::Y],[z,V::X,V::X,V::X+V::Y],
        [z,V::X,V::new(0.5,0.,0.),V::new(0.5,0.,1.)],
        [z,V::X,V::ONE,V::ONE+V::X],[z,V::X,V::X*2.,V::X*3.],
        [z,V::X,-V::X,-V::X*2.],
    ];
    for _ in 0..48 {inputs.push([point(),point(),point(),point()]);}
    for [a,b,c,d] in inputs {
        let mut w=vec![1];
        let (p,q)=rounded::segments([a,b],[c,d]);
        for v in [a,b,c,d,rounded::closest(c,[a,b]),p,q] {put(&mut w,v);}
        w.push(rounded::spans_face(b-a,d) as u32);
        emit("segments",w);
    }
    for (axis,n) in [(V::X,V::X*0.5),(V::X,V::X*f32::from_bits(0x3f000001)),(z,V::Y),(V::X,-V::Y)] {
        let mut w=vec![2]; put(&mut w,axis);put(&mut w,n);
        w.push(rounded::spans_face(axis,n) as u32);
        emit("span",w);
    }
    let mut paths=vec![
        (z,V::Y,1.,z,V::Y,1.,z),(z,V::Y,1.,z,V::Y,1.,V::Z),
        (z,V::Y,1.,V::X,V::Y,1.,z),(z,V::Y,1.,V::X,-V::Y,0.5,z),
        (z,V::Y,1.,V::Y,V::Y,1.,z),(z,V::Y,0.,z,V::Y,0.,z),
        (z,V::Y,1.,V::X,V::Z,1.,V::X),(z,V::Y,1.,V::X,V::Y,0.,z),
        (z,V::Y,1.,V::X+V::Y*2.,V::Y,1.,z),(z,V::Y,1.,V::X+V::Y*1.999,V::Y,1.,z),
        (z,V::Y,1.,V::X,V::new(0.005,1.,0.).normalize_or_zero(),1.,z),
        (z,V::Y,1.,V::X,V::new(0.012,1.,0.).normalize_or_zero(),1.,z),
    ];
    for _ in 0..32 {
        paths.push((point(),point().normalize_or_zero(),1.25,point(),point().normalize_or_zero(),0.75,z));
    }
    for (a,u,ha,b,v,hb,last) in paths {
        let (ra,rb)=(0.25f32,0.375f32);
        let mut w=vec![3];
        for p in [a,u,b,v,last] {put(&mut w,p);}
        w.extend([ra,ha,rb,hb].map(f32::to_bits));
        put_patch(&mut w,rounded::pair(&capsule(a,u,ra,ha),&capsule(b,v,rb,hb),last));
        emit("pair",w);
    }

    let g=Geometry{kind:Kind::Box(V::ONE),centre:z,axes:[V::X,V::Y,V::Z]};
    for i in 0..6 {
        for p in [z,V::X,V::Y,V::Z,V::ONE,-V::ONE,V::new(-1.,1.,0.),V::new(0.,-1.,1.)] {
            let mut w=vec![4,i as u32];
            put(&mut w,p);w.push(clip::feature(&g,i,p));
            emit("box",w);
        }
    }
    for n in 0..=10 {
        for round in 0..4 {
            let normal=if round==0 { V::Z } else { point().normalize_or_zero() };
            let mut poly:Vec<_>=(0..n).map(|_|point()).collect();
            if n==4 && round==0 { poly=vec![z,V::X,V::ONE-V::Z,V::Y]; }
            let mut w=vec![5,n];
            put(&mut w,normal);
            for &v in &poly {put(&mut w,v);}
            let mut contacts:Vec<_>=poly.iter().enumerate().map(|(i,&a)|Witness{
                a,b:a+normal*(i as f32-3.5),
                feature:if round==1 {[(i%2) as u32,0]} else {[n-i as u32, (i%3) as u32]},
            }).collect();
            let mut row=vec![6,n];put(&mut row,normal);
            for c in &contacts {put(&mut row,c.a);put(&mut row,c.b);row.extend(c.feature);}
            put_patch(&mut row,clip::reduce(normal,&mut contacts));
            emit("reduce",row);
            clip::plane(&mut poly,&mut Vec::new(),z,normal);
            w.push(poly.len() as u32);
            for &v in &poly {put(&mut w,v);}
            emit("plane",w);
        }
    }
    let tetra=vec![z,V::X,V::Y,V::Z];
    let faces=vec![vec![0,2,1],vec![0,1,3],vec![0,3,2],vec![1,2,3]];
    hull(tetra.clone(),faces.clone());
    hull(Vec::new(),faces.clone());
    hull(tetra.clone(),Vec::new());
    for value in [f32::NAN,f32::INFINITY,f32::NEG_INFINITY] {
        let mut vertices=tetra.clone();
        vertices.push(V::new(1.,value,3.));
        hull(vertices,faces.clone());
    }
    for f in [vec![],vec![1,2],vec![0,1,4],vec![0,1,u32::MAX],vec![0,1,1],vec![0,1,2],vec![0,2,1,1],vec![0,2,1,3]] {
        let mut other=faces.clone();
        other[0]=f;
        hull(tetra.clone(),other);
    }
    let mut repeated=faces.clone();
    repeated.push(faces[0].clone());
    hull(tetra.clone(),repeated.clone());
    repeated.push(faces[0].clone());
    hull(tetra.clone(),repeated);
    let mut open=faces.clone();
    open[2]=faces[1].clone();
    hull(tetra.clone(),open);
    for factor in [1e-30,1e-6,0.25,2.,256.,1e16,1e30] {
        hull(tetra.iter().map(|&v|v*factor).collect(),faces.clone());
    }
    let box_faces:Vec<_>=(0..6).map(|j|g.face(j).to_vec()).collect();
    for i in 0..12 {
        let a=point();
        let scale=V::new(1.+i as f32,2.,3.);
        let vs=(0..8).map(|id|a+scale*g.local_point(id)).collect();
        hull(vs,box_faces.clone());
    }
    let small=vec![z,V::X*0.25,V::Y*0.25,V::Z*0.25,-V::Z*1e-6];
    hull(small,faces.clone());
    let mut odd=faces.clone();
    odd.push(vec![1,2,3]);
    hull(tetra.clone(),odd);
    for (j,(a,b)) in resting_pairs().into_iter().enumerate() {
        if j%37==0 { sat_row(0,a,b); }
    }
    for (j,(a,b)) in turned_pairs().into_iter().enumerate() {
        if j%193==0 { sat_row(0,a,b); }
    }
    let (a,b,_,_)=nearly_separated();
    sat_row(0,a,b);
    let turned = |axis: V, centre: V| Geometry {
        axes: [V::X,V::Y,V::Z].map(|v| Quat::from_axis_angle(axis,0.785).rotate(v)),
        ..cube(centre,0.,0.)
    };
    sat_row(0,turned(V::Z,z),turned(V::X,V::new(0.01,1.4,0.02)));
    sat_row(0,cube(z,0.,0.),cube(z,0.,0.));
    for id in 1..=3 {
        for delta in [V::ZERO,V::new(0.23,0.51,-0.31),V::new(1.2,2.4,-0.1)] {
            let mut a=cube(z,0.,0.);
            let mut b=cube(delta,0.15,-0.43);
            let h=Kind::Hull(Shared::new(ConvexHull3D::seal(tetra.clone(),faces.clone()).unwrap()));
            if id&1!=0 {a.kind=h.clone();}
            if id&2!=0 {b.kind=h.clone();}
            sat_row(id,a,b);
        }
    }
    for id in [0u32,2] {
        let mut b=cube(z,0.,0.);
        if id==2 {
            b.kind=Kind::Hull(Shared::new(ConvexHull3D::seal(tetra.clone(),faces.clone()).unwrap()));
        }
        for (i,p) in [V::ZERO,V::X,V::ONE,V::new(1.,0.2,0.2),V::new(0.3,0.3,-0.1),
                      V::new(-0.125,0.25,0.125),V::new(0.,-1.,0.),V::new(0.,1.,1.),point(),point(),point(),point()].into_iter().enumerate() {
            for cap in [0usize,1,24] {
                let axis=if i%2==0 {V::Y} else {V::new(0.,1.,0.05).normalize_or_zero()};
                let half=if i%3==0 {0.} else {0.375};
                let a=capsule(p,axis,0.25,half);
                let mut row=vec![9,id];
                put(&mut row,p);put(&mut row,V::Y*half);
                for v in a.axes {put(&mut row,v);}
                put(&mut row,b.centre);
                put(&mut row,V::ONE*0.5);
                for v in b.axes {put(&mut row,v);}
                row.push(cap as u32);
                put_patch(&mut row,rounded::against(&a,&b,cap));
                emit("rounded",row);
            }
        }
    }
    for half in [0.,0.5,6.] {
        let centre=V::new(0.,-1.,2.);
        let axis=V::new(1.,1.,0.).normalize_or_zero();
        let a=capsule(centre,axis,0.25,half);
        let mut row=vec![10,half.to_bits()];
        let ([p,q],r)=rounded::core(&a);
        for v in [centre,axis,p,q] {put(&mut row,v);}
        row.push(r.to_bits());
        emit("core",row);
    }
    codec();
    terrain();
    boundaries();
}

fn sat_row(mode:u32,a:Geometry,b:Geometry) {
    let mut row=vec![8,mode];
    for g in [&a,&b] {
        put(&mut row,g.centre);
        put(&mut row,if let Kind::Box(h)=g.kind {h} else {V::ZERO});
        for axis in g.axes {put(&mut row,axis);}
    }
    put_patch(&mut row,poly::sat(&a,&b,&mut GeoScratch::default()));
    emit("sat",row);
}

fn hull(v:Vec<V>,faces:Vec<Vec<u32>>) {
    let mut src=vec![v.len() as u32,faces.len() as u32,faces.iter().map(|f|f.len() as u32).sum()];
    for &p in &v { put(&mut src,p); }
    let mut pos=0;
    src.push(0);
    for f in &faces { pos+=f.len() as u32; src.push(pos); }
    src.extend(faces.iter().flatten());
    let mut w=vec![7,src.len() as u32,0];
    w.extend(&src);
    match ConvexHull3D::seal(v,faces) {
        Ok(h) => {
            let g=Geometry{kind:Kind::Hull(Shared::new(h.clone())),centre:V::ZERO,axes:[V::X,V::Y,V::Z]};
            w.extend(&src[..3]);
            w.push(g.edges().len() as u32);
            put(&mut w,h.lo);
            put(&mut w,h.hi);
            w.push(h.inner_radius.to_bits());
            w.extend(&src[3..]);
            for j in 0..g.face_count() { put(&mut w,g.normal(j)); }
            w.extend(g.edges().iter().flatten());
        }
        Err(StepError::Invalid(why)) => {
            w[2]=match why {
                "closed hull"=>1,"nonfinite scalar"=>2,"hull indices"=>3,
                "convex hull plane"=>4,"convex face winding"=>5,"hull edge incidence"=>6,
                _=>panic!("{why}"),
            };
        }
        Err(e) => panic!("{e:?}"),
    }
    emit("hull",w);
}

use exact_game_data::{DecodeError, Reader, Writer};
fn emit_bytes(tag:u32,data:&[u8]) {
    print!("codec ");
    for &b in tag.to_le_bytes().iter().chain(data) { print!("{b:02x}"); }
    println!();
}

fn sample(bytes: &[u8]) {
    let mut reader = Reader::new(bytes);
    reader.take(3).unwrap();
    let (code, loc, why) = match ConvexHull3D::decode(&mut reader) {
        Ok(mesh) => {
            let mut saved = Writer::new();
            mesh.encode(&mut saved);
            assert_eq!(saved.as_bytes(), &bytes[3..reader.position()]);
            (0, 0, 0)
        }
        Err(DecodeError::End { at }) => (1, at, 0),
        Err(DecodeError::Invalid { at, what }) => {
            let reason = match what {
                "a count within the bytes" => 3,
                "invalid sealed topology" => 0x5033,
                _ => panic!("unexpected invalid: {what}"),
            };
            (2, at, reason)
        }
        Err(other) => panic!("{other:?}"),
    };
    let mut record = Vec::new();
    for word in [code, loc, why, reader.position()] {
        record.extend((word as u32).to_le_bytes());
    }
    record.extend(bytes);
    emit_bytes(11,&record);
}


fn codec() {
    let mut w=Writer::new();
    ConvexHull3D::shape().encode(&mut w);
    emit_bytes(12,w.as_bytes());
    let faces=vec![vec![0u32,2,1],vec![0,1,3],vec![0,3,2],vec![1,2,3]];
    let vertices=vec![V::ZERO,V::X,V::Y,V::Z];
    w.clear();
    vertices.encode(&mut w);
    faces.encode(&mut w);
    let mut data=vec![1u8,2,3];
    data.extend(w.as_bytes());
    for k in 3..=data.len() { sample(&data[..k]); }
    for i in [3,7,55,59,63,75,91,107,119] {
        for value in [0u32,1,4,0x7fc00000,u32::MAX] {
            let mut b=data.clone();
            b[i..i+4].copy_from_slice(&value.to_le_bytes());
            sample(&b);
        }
    }
    data.extend([5,6,7]);
    sample(&data);
}

fn terrain() {
    use exact_game_physics_sources::{MaterialShape as Shape,rigid::Window};
    let z=V::ZERO;
    let triples=[
        [z,V::ONE,z],[-V::ONE,V::ONE,z],[z,z,z],[z,V::X,V::Y],
        [V::X,V::Z,V::Y],[V::splat(f32::NEG_INFINITY),z,V::Y],
        [V::splat(f32::MAX*0.75),V::splat(f32::MAX),z],
        [V::new(1.,2.,-3.),V::new(7.,5.,8.),V::new(-4.,0.1,0.75)],
        [z,V::new(1.,0.,1.),z],[z,V::new(0.,1.,1.),z],[z,V::new(1.,1.,0.),z],
        [V::splat(-f32::MAX),V::splat(f32::MAX),z],
        [z,V::X*1e-35,V::Y*1e-30],[z,V::X*1e30,V::Y*1e20],
    ];
    for (i,[a,b,c]) in triples.into_iter().enumerate() {
        for tag in 0..3 {
            if tag==1 && i>0 {continue;}
            let input=match tag {
                0=>Shape::Box(Window{min:a,max:b}),
                1=>Shape::Line([[0.;2];2]),
                _=>Shape::Facet([a,b,c].map(|p|[p.x,p.y,p.z])),
            };
            let mut row=vec![13,tag];
            for v in [a,b,c] {put(&mut row,v);}
            match Geometry::source_material(input) {
                Ok(g)=>{
                    row.push(0);
                    put(&mut row,g.centre);
                    match &g.kind {
                        Kind::Box(h)=>put(&mut row,*h),
                        Kind::Hull(h)=>{
                            for v in [h.lo,h.hi] {put(&mut row,v);}
                            row.push(h.inner_radius.to_bits());
                            for v in &h.vertices {put(&mut row,*v);}
                            for face in 0..g.face_count() {
                                let f=g.face(face);
                                row.push(f.len() as u32);
                                row.extend(f);
                                put(&mut row,g.normal(face));
                            }
                            row.extend(g.edges().iter().flatten());
                        }
                        _=>unreachable!(),
                    }
                }
                Err(StepError::Invalid(why))=>row.push(match why{
                    "planar terrain in spatial material"=>1,
                    "nonfinite scalar"=>2,"box extents"=>3,"triangle area"=>4,_=>panic!("{why}"),
                }),
                Err(e)=>panic!("{e:?}"),
            }
            emit("material",row);
        }
    }
}
fn point_row(row:&mut Vec<u32>,p:Witness){
    put(row,p.a);put(row,p.b);row.extend(p.feature);
}
fn boundaries(){
    let (x,y,z,o)=(V::X,V::Y,V::Z,V::ZERO);
    let mut seed=0x2caf47b9u32;
    let mut draw=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed as i32 as f32)/2147483648.};
    for (a,b,lo,hi) in [(-1f32,9.,0.8,1.),(9.,-1.,0.,0.2),(-1.,1.,f32::NAN,1.),(1.,-1.,0.,f32::NAN),(0.,-1.,0.,-0.),(-0.,-1.,0.,0.),(-f32::MIN_POSITIVE,f32::MAX,-0.,1.),(1.,0.,0.,2.)]{
        let mut span=[lo,hi];
        rounded::clip_interval(&mut span,[a,b]);
        let mut w=vec![0];
        w.extend([lo,hi,a,b,span[0],span[1]].map(f32::to_bits));
        emit("clip",w);
    }
    for [a,b,c,d] in [[-o,-o,x,y],[o,x,o,x*1e-30],[-o,x,-o,-o],[-o,x,-o,y],
                      [o,x*1e-25,y,z],[x,y,-o,-o],[o,x*1e-20,y,y+z*1e-10]]{
        let mut w=vec![1];
        let (p,q)=rounded::segments([a,b],[c,d]);
        for v in [a,b,c,d,rounded::closest(c,[a,b]),p,q]{put(&mut w,v);}
        w.push(rounded::spans_face(b-a,d) as u32);
        emit("segments",w);
    }
    for (half,n) in [(5e-6f32,x),(5e-6f32.next_up(),x),(1.,V::new(1.,0.01,0.))]{
        let mut w=vec![3];
        for p in [o,y,o,y,n]{put(&mut w,p);}
        w.extend([0.25,half,0.375,half].map(f32::to_bits));
        put_patch(&mut w,rounded::pair(&capsule(o,y,0.25,half),&capsule(o,y,0.375,half),n));
        emit("pair",w);
    }
    let witness=|a:V,i:usize|Witness{a,b:o,feature:[i as u32,7-i as u32]};
    for j in 0..40{
        let coords=match j{
            0=>vec![x,y,z,-V::ONE],
            1=>vec![x,y,z,-x],
            2=>vec![x,x,x,x],
            3=>vec![o,x,y,z],
            4=>vec![x,y,z],
            5=>vec![x,x+y],
            6=>vec![V::splat(f32::NAN)],
            _=>(0..1+j%4).map(|_|V::new(draw(),draw(),draw())).collect(),
        };
        let input:Vec<_>=coords.iter().enumerate().map(|(i,&p)|witness(p,i)).collect();
        let (hit,kept)=rounded::probe_simplex(&input);
        let mut w=vec![14,input.len() as u32];
        for p in input {point_row(&mut w,p);}
        w.push(kept.len() as u32);
        point_row(&mut w,hit);
        for p in kept {point_row(&mut w,p);}
        emit("simplex",w);
    }
    for g in [-2f32,-1.,0.,0.25,1.,2.]{
        for score in [-1.,-0.1,0.,1.,2.]{
            for tol in [0.,0.25]{
                let mut w=vec![15];
                w.extend([g,0.,1.,score,tol,0.].map(f32::to_bits));
                w.push(poly::probe_screen(g,0.,1.,score,tol,0.) as u32);
                emit("screen",w);
            }
        }
    }
    for shape in 0..2{
        let mut g=cube(o,0.,0.);
        let half=V::new(1e-5,0.25,0.5);
        if shape==0 {g.kind=Kind::Box(half);}
        else{
            g.kind=Kind::Hull(Shared::new(ConvexHull3D::seal(vec![o,x,y,z],
                vec![vec![0,2,1],vec![0,1,3],vec![0,3,2],vec![1,2,3]]).unwrap()));
        }
        for id in 0..g.edges().len(){
            for (n,p) in [(o,o),(y,o),(x+y,y*0.5+x*1e-5),(z,x*0.5+y*1e-5),(x,y*0.5+z*1e-5)]{
                let mut w=vec![16,shape,id as u32];
                for v in [n,p,half]{put(&mut w,v);}
                w.extend(poly::probe_lookup(&g,id,n,p));
                emit("lookup",w);
            }
        }
    }
    for count in 0..=4{
        let patch=||Patch{n:x,points:core::array::from_fn(|i|witness(y*(i as f32),i)),count,..Default::default()};
        let mut w=vec![17];put_patch(&mut w,patch());put_patch(&mut w,rounded::probe_flip(patch()));
        emit("flip",w);
    }
    for length in [0f32,1e-5,1e-5f32.next_up(),0.25]{
        for tilt in [1f32,0.9999,0.9999f32.next_down()]{
            let g=cube(o,0.,0.);
            let seg=[x,x+y*length];
            let base=||Patch::single(-x*tilt,seg[0],seg[1],[3,4]);
            let mut w=vec![18];for v in seg {put(&mut w,v);}
            put_patch(&mut w,base());
            put_patch(&mut w,rounded::probe_span(seg,0.25,&g,base()));
            emit("span_face",w);
        }
    }
    for (id,vs) in [vec![y,-y],vec![o,x,y*1e-12],vec![o,y*1e-12,x+y*1e-12,x],vec![o,x*2.,x-y,x+y],vec![o,x*2.,x-y,x+y,x],vec![o,x,x*2.,x*3.]].into_iter().enumerate(){
        let mut v:Vec<_>=vs.iter().enumerate().map(|(i,&a)|Witness{a,b:a,feature:if id==0 {[0,0]}else{[i as u32,1]}}).collect();
        let mut w=vec![6,v.len() as u32];put(&mut w,z);
        for p in &v {point_row(&mut w,*p);}
        put_patch(&mut w,clip::reduce(z,&mut v));
        emit("reduce",w);
    }
    for [a,b,c,d] in [[o,o,o,x*1e-30],[-o,x*1e16,-x*1e-33,y],[o,x*1e-15,y,y+z*1e-15]]{
        let mut w=vec![1];
        let (p,q)=rounded::segments([a,b],[c,d]);
        for v in [a,b,c,d,rounded::closest(c,[a,b]),p,q] {put(&mut w,v);}
        w.push(rounded::spans_face(b-a,d) as u32);
        emit("segments",w);
    }
    for (id,vs) in [vec![o,x,x*2.,x*3.,o],vec![o,x*2.,x-y,x+y*1e-9],vec![o,x*2.,x-y,x+y*1e-9,x]].into_iter().enumerate(){
        let mut v:Vec<_>=vs.iter().enumerate().map(|(i,&a)|Witness{a,b:a,feature:[if id==0&&i==4 {0}else{i as u32},1]}).collect();
        let mut row=vec![6,v.len() as u32];put(&mut row,z);
        for p in &v {point_row(&mut row,*p);}
        put_patch(&mut row,clip::reduce(z,&mut v));
        emit("reduce",row);
    }
    let mut g=cube(o,0.,0.);
    g.kind=Kind::Hull(Shared::new(ConvexHull3D::seal(vec![o,x*2.,y,z],
        vec![vec![0,2,1],vec![0,1,3],vec![0,3,2],vec![1,2,3]]).unwrap()));
    let edge=(1e-10f32-1e-5f32*1e-5).sqrt();
    for (id,n,p) in [(0,z,x*0.5+y*1e-5+z*edge),(1,x,z*0.5+x*1e-5+y*edge)]{
        let mut w=vec![19,2,id as u32];
        for v in [n,p,o]{put(&mut w,v);}
        w.extend(poly::probe_lookup(&g,id,n,p));
        w.push(poly::probe_reach(&g).to_bits());
        emit("reach",w);
    }


    for l in [1e-12f32.next_down(),1e-12,1e-12f32.next_up()]{
        for gap in [-1f32,0.,1.]{
            for k in 0..2{
                let (skip,n,score)=poly::probe_axis(l,x,k,gap,0.125);
                let mut w=vec![20,l.to_bits(),k as u32,gap.to_bits(),0.125f32.to_bits()];
                put(&mut w,x);
                w.push(skip as u32);put(&mut w,n);w.push(score.to_bits());
                emit("axis",w);
            }
        }
    }
    for d in [1e-5f32.next_down(),1e-5,1e-5f32.next_up(),-1e-5]{
        let mut w=vec![21,1f32.to_bits(),0];
        for p in [x*d,o,x]{put(&mut w,p);}
        w.push(rounded::probe_better(1.,0.,x*d,o,x) as u32);
        emit("extreme",w);
    }
    let pts=[witness(x,0),witness(y,1),witness(z,2)];
    for count in 1..=pts.len(){
        for id in 0..4{
            let next=witness(o,id);
            let mut w=vec![22,count as u32];
            for p in &pts[..count]{point_row(&mut w,*p);}
            point_row(&mut w,next);
            w.push(rounded::probe_seen(&pts[..count],next) as u32);
            emit("seen",w);
        }
    }
}
