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
}
