use super::*;
use exact_game_physics_sources::rigid::PartFeature;
fn emit(label:&str,row:Vec<u32>){
    print!("{label} ");
    for word in row {for x in word.to_le_bytes(){print!("{x:02x}");}}
    println!();
}
fn v(w:&mut Vec<u32>,p:V){w.extend([p.x,p.y,p.z].map(f32::to_bits));}
fn option(w:&mut Vec<u32>,p:Option<V>){
    w.push(p.is_some() as u32);
    v(w,p.unwrap_or_default());
}
fn direction(request:V,cuts:&[V]){
    let mut row=vec![0,cuts.len() as u32];
    v(&mut row,request);
    for &p in cuts{v(&mut row,p);}
    option(&mut row,closest_normal(request,cuts));
    emit("direction",row);
}
fn surface(i:usize)->Vec<Triangle>{
    let mut faces=Vec::new();
    for j in 0..(1+i%4){
        let x=j as f32*3.;
        let y=if i%2==0 {0.}else{0.5};
        let features=std::array::from_fn(|k|PartFeature{ordinal:(17*i+j*7+k) as _,exposed:(i+2*j+k)%3!=0});
        let neighbors=std::array::from_fn(|k|((i+k)%3!=0).then_some([x-0.25+k as f32,-0.5,2.]));
        let fans=std::array::from_fn(|k| (0..((i+j+2*k)%5)).map(|l|[x-l as f32,(k as f32)-1.,-1.]).collect());
        let points=[[x,0.,0.],[x,y,1.],[x+1.,0.,0.]];
        faces.push(Triangle{points,features,neighbors,fans});
    }
    if i==0 {faces[0].points[0]=faces[0].points[1];}
    faces
}
fn probe_surface(i:usize,request:V){
    let faces=surface(i);
    let mut row=vec![1,0,faces.len() as _];
    for f in &faces{
        for p in f.points{row.extend(p.map(f32::to_bits));}
        for a in f.features{row.extend([a.ordinal,a.exposed as u32]);}
        for k in 0..3{
            row.extend([f.neighbors[k].is_some() as u32,f.fans[k].len() as u32]);
            for p in f.neighbors[k].iter().chain(&f.fans[k]){row.extend(p.map(f32::to_bits));}
        }
    }
    row[1]=(row.len()-2) as u32;
    match TriMesh3D::source_patch(&faces){
        Err(StepError::Invalid("triangle area"))=>row.push(4),
        Err(err)=>panic!("{err:?}"),
        Ok(m)=>{
            row.push(0);
            let out=m.surface_rows(faces.len());
            row.push(out.len() as u32);
            row.extend(out);
            v(&mut row,request);
            for j in 0..faces.len(){
                for k in 0..7{option(&mut row,m.source_normal(j,k,request));}
            }
            let x=i as f32*0.25;
            let mut g=Geometry{kind:Kind::Mesh(Shared::new(m)),centre:V::new(x,-x,1.),axes:[V::X,V::Y,V::Z]};
            if i%3==1 {g.axes=[-V::Y,V::X,V::Z];}
            if i%3==2 {g.axes=[V::new(0.8,0.,0.6),V::Y,V::new(-0.6,0.,0.8)];}
            if i==4 {g.centre=V::X*1e10;}
            let bound=Aabb{min:V::new(-1.,-x,-2.),max:V::new(x,0.,1.)};
            let slop=if i%2==1{0.03125}else{0.};
            for p in [g.centre,g.axes[0],g.axes[1],g.axes[2],bound.min,bound.max]{v(&mut row,p);}
            row.push(f32::to_bits(slop));
            for p in g.local_xz(bound,slop).into_iter().flatten(){
                let bits=p.to_bits();
                row.extend([bits as u32,(bits>>32) as u32]);
            }
        }
    }
    emit("surface",row);
}
pub fn run(){
    direction(V::new(1.,0.1,0.9).normalize_or_zero(),&[V::X,-V::X,-V::Y,V::new(0.,-1.,1.).normalize_or_zero()]);
    direction(V::new(-1.,1.,1.).normalize_or_zero(),&[V::Z,-V::X,-V::Y]);
    direction(-V::Y,&[V::X,-V::X,-V::Y,V::Z,-V::Z]);
    for i in 0..160{
        let x=(i%13) as f32-6.;
        let y=(i%11) as f32-5.;
        let z=(i%7) as f32-3.;
        let request=V::new(x,y,z).normalize_or_zero();
        let pool=[V::X,-V::Y,V::Z,V::new(y,z,x).normalize_or_zero(),-V::Z,-V::X,V::Y];
        direction(request,&pool[..i%8]);
        if i<64{probe_surface(i,request);}
    }
    path_cases();
    walk_cases();
}

// Read-only observation of the original private fields in a scratch build.
impl TriMesh3D {
    pub fn surface_rows(&self, visible: usize) -> Vec<u32> {
        let n = self.vertices.len();
        let t = self.triangles.len();
        let v = |p: V| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
        let mut out = vec![
            n as u32,
            t as u32,
            self.clusters.len() as u32,
            self.nodes.len() as u32,
            self.plane_eps.to_bits(),
        ];
        out.extend(v(self.lo));
        out.extend(v(self.hi));
        out.extend(self.vertices.iter().copied().flat_map(v));
        out.extend(self.triangles.iter().flatten());
        out.extend(self.normals[..visible].iter().copied().flat_map(v));
        out.resize(out.len()+3*(t-visible),0);
        out.extend(self.neighbors[..visible].iter().flatten());
        out.resize(out.len()+3*(t-visible),0);
        let mut at = 0;
        out.push(at);
        for rows in &self.incident {
            at += rows.len() as u32;
            out.push(at);
        }
        // Ghost vertices have no incidence list of their own.
        out.resize(out.len()+n-3*visible,at);
        out.extend(self.incident.iter().flatten());
        out.resize(out.len()+3*t-at as usize,0);
        for list in [&self.clusters, &self.representatives] {
            out.extend(list);
            out.resize(out.len() + t - list.len(), 0);
        }
        out.extend(self.interior[..visible].iter().map(|&b| u32::from(b)));
        out.resize(out.len()+t-visible,0);
        out.extend(self.spans.iter().flatten().map(|x| x.to_bits()));
        out.resize(out.len() + 2 * (t - self.spans.len()), 0);
        for node in &self.nodes {
            out.extend(v(node.lo));
            out.extend(v(node.hi));
            out.extend([node.end, node.triangle]);
        }
        out.resize(out.len() + 8 * (2 * t - self.nodes.len()), 0);

        out
    }
}
fn grid()->Geometry{
    let mut vertices=Vec::new();
    let mut triangles=Vec::new();
    for j in 0..4{
        let a=V::X*(j as f32*2.);
        vertices.extend([a,a+V::Y,a+V::X]);
        triangles.push([j*3,j*3+1,j*3+2]);
    }
    let m=TriMesh3D::seal(vertices,triangles).unwrap();
    Geometry{kind:Kind::Mesh(Shared::new(m)),centre:V::ZERO,axes:[V::X,V::Y,V::Z]}
}
fn proxy(g:Geometry,bound:Aabb,index:u32)->Proxy{
    let shape=if g.len()>1{Some(ShapeRef{ordinal:0,table_kind:2})}else{None};
    let id=EntityKey{index,generation:1};
    let mut body=Body{id,..Body::default()};
    body.rigid.motion_kind=MotionKind::DYNAMIC;
    body.saved.flags=0;
    let inputs=inputs::Inputs{mass:None,shape,pose:None,relative:Pose::IDENTITY};
    Proxy{id,body,collider:None,material:Default::default(),rolling:0.,core_reach:0.,bound,parts:g.clone(),placed:g,inputs}
}
fn path_cases(){
    let path=|row:&mut Vec<u32>,(id,b):(u32,Aabb)|{
        row.push(id);
        v(row,b.min);
        v(row,b.max);
    };
    for i in 0..64{
        let indexed=i%5!=0;
        let n=i%31;
        let k=(i*7)%(n+1);
        let raw=(0..n).map(|j|{
            let id=((j*29+i*17)%11) as u32;
            let p=V::new(j as f32,i as f32,-(j as f32));
            (id,Aabb{min:p-V::ONE,max:p+V::ONE})
        }).collect::<Vec<_>>();
        let mut row=vec![2,n as u32,k as u32,indexed as u32];
        for &p in &raw{path(&mut row,p);}
        let paths=crate::mesh_windows::paths_for_k(indexed,&raw[..k],&raw[k..]);
        row.push(paths.len() as u32);
        for p in paths{path(&mut row,p);}
        emit("paths",row);
    }
}
fn walk_cases(){
    let grid=grid();
    let convex=Geometry{kind:Kind::Box(V::ONE),centre:V::ZERO,axes:grid.axes};
    for i in 0..72{
        let low=i%2==0;
        let active=i%7!=0;
        let at=(i%5,(i/5)%5);
        let x=(i%9) as f32;
        let b=Aabb{min:V::new(x-1.,-0.1,-0.5),max:V::new(x+1.,2.,0.5)};
        let (a,c)=if low{(grid.clone(),convex.clone())}else{(convex.clone(),grid.clone())};
        let first=proxy(a,b,0);
        let second=proxy(c,b,1);
        let mut row=vec![3,low as u32,active as u32,at.0 as u32,at.1 as u32];
        v(&mut row,b.min);v(&mut row,b.max);
        let pairs=step::all_parts(&first,&second,active).collect::<Vec<_>>();
        row.push(pairs.len() as u32);
        for (u,v) in pairs{row.extend([u as u32,v as u32]);}
        crate::mesh_windows::window_for_k(first,second,low,active,at,&mut row);
        emit("walk",row);
    }
}
