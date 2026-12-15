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
    surface_input(&mut row,&faces);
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
    source_cases();
    discover_cases();
    ordinary_cases();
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
fn source_cases(){
    for i in 0..312{
        let faces=surface(1+i%8);
        let mut g=match Geometry::source_patch(&faces){
            Ok(g)=>g,
            Err(StepError::Invalid("triangle area"))=>{
                emit("contact_error",vec![4,4]);
                continue;
            }
            Err(err)=>panic!("{err:?}")
        };
        let lift=(i%6) as f32*0.125-0.25;
        if i%11==0{g.centre=V::new(1e6,0.,-1e5);}
        if i%7==1{g.axes=[V::X,V::Z,-V::Y];}
        let kind=match (i/6)%3{
            0=>Kind::Round{radius:0.1875,half:0.},
            1=>Kind::Round{radius:0.125,half:0.5},
            _=>Kind::Box(V::new(0.375,0.25,0.5))
        };
        let location=match (i/18)%6{
            0=>V::new(0.25,lift,0.25),
            1=>V::new(-0.0625,lift,0.),
            2=>V::new(0.,lift,1.0625),
            3=>V::new(0.625,lift,0.5),
            4=>V::new(3.375,lift,0.625),
            _=>V::new(8.,lift,-2.)
        };
        let mut other=Geometry{kind,centre:g.vertex(location),axes:[g.axes[1],g.axes[0],-g.axes[2]]};
        if i>=216 {
            let angle=-0.15*(1+(i/6)%6) as f32;
            let q=exact_game_math::Quat::from_axis_angle(V::Z,angle);
            other.axes=[q.rotate(-V::Y),q.rotate(V::X),V::Z].map(|p|g.vector(p));
            other.kind=Kind::Round{radius:0.125,half:0.75};
            other.centre=g.vertex(V::new(0.25,lift+0.125,0.25));
        }
        let last=if i%4<2{g.axes[1]}else{V::ZERO};
        let mut scratch=GeoScratch::default();
        if i%5==0{scratch.side=Some(g.centre+g.axes[1]);}
        let rev=i>=108;
        let mut row=vec![4,0,faces.len() as u32];
        surface_input(&mut row,&faces);
        row[1]=(row.len()-2) as u32;
        frame(&mut row,&g);frame(&mut row,&other);
        v(&mut row,last);option(&mut row,scratch.side);
        row.push(rev as u32);
        let (a,b)=if rev{(other.part(0),g.part(0))}else{(g.part(0),other.part(0))};
        let patch=source_contact(Some(rev as usize),&a,&b,(last,0.03125),&mut scratch);
        write_patch(&mut row,&patch);
        let names=faces.iter().map(|f|f.features).collect::<crate::source_geometry::Names>();
        for raw in 0..7*faces.len(){
            row.push(crate::source_geometry::feature(&names,raw as u32));
        }
        emit("contact",row);
    }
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
fn write_patch(w:&mut Vec<u32>,patch:&Patch){
    v(w,patch.n);
    w.extend([patch.count as u32,patch.lower_bound.is_some() as u32,patch.lower_bound.unwrap_or_default().to_bits(),patch.degraded as u32]);
    let hit=|w:&mut Vec<u32>,h:Witness|{v(w,h.a);v(w,h.b);w.extend(h.feature);};
    for h in patch.points{hit(w,h);}
    let nearest=patch.nearest();
    w.push(nearest.is_some() as _);
    let (gap,h)=nearest.unwrap_or_default();w.push(gap.to_bits());hit(w,h);
}

fn surface_input(row:&mut Vec<u32>,faces:&[Triangle]){
    for f in faces{
        for p in f.points{row.extend(p.map(f32::to_bits));}
        for a in f.features{row.extend([a.ordinal,a.exposed as u32]);}
        for k in 0..3{
            row.extend([f.neighbors[k].is_some() as u32,f.fans[k].len() as u32]);
            for p in f.neighbors[k].iter().chain(&f.fans[k]){row.extend(p.map(f32::to_bits));}
        }
    }
}

fn discover_cases(){
    let grid=grid();
    let convex=Geometry{kind:Kind::Box(V::ONE),centre:V::ZERO,axes:grid.axes};
    for i in 0..90{
        let low=i%2==0;
        let seen=(i/2)%4;
        let x=(i%10) as f32;
        let bound=Aabb{min:V::new(x-2.,-0.1,-0.5),max:V::new(x+1.,2.,0.5)};
        let remote=Aabb{min:V::ONE*20.,max:V::ONE*21.};
        let (a,c)=if low{(grid.clone(),convex.clone())}else{(convex.clone(),grid.clone())};
        let first=proxy(a,remote,0);
        let second=proxy(c,remote,1);
        let path=(i%7!=0).then_some(bound);
        let mut row=vec![5,low as u32,seen,path.is_some() as u32];
        v(&mut row,bound.min);v(&mut row,bound.max);
        crate::mesh_windows::discover_for_k(first,second,low,path,seen,&mut row);
        emit("discover",row);
    }
}

fn ordinary_cases(){
    use step::Walk;
    let mesh=grid();
    let empty=Geometry{kind:Kind::Empty,centre:V::ZERO,axes:mesh.axes};
    let cube=Geometry{kind:Kind::Box(V::ONE),centre:V::ZERO,axes:mesh.axes};
    let bound=Aabb{min:-V::ONE,max:V::ONE};
    let mut walk=();
    for (i,a) in [(0,empty.clone()),(2,cube.clone()),(4,mesh.clone())]{
        for (j,b) in [(0,empty.clone()),(2,cube.clone()),(4,mesh.clone())]{
            let first=proxy(a.clone(),bound,7);
            let second=proxy(b,bound,9);
            let pair=Pair{low:first.id,high:second.id};
            let index=Derived::default();
            for enabled in [false,true]{
                for at in [(0usize,0usize),(3,5),(usize::MAX,17),(29,usize::MAX)]{
                    let mut row=vec![6,i,j,enabled as u32];
                    let wide=|row:&mut Vec<u32>,n:usize|row.extend([n as u32,((n as u64)>>32) as u32]);
                    wide(&mut row,at.0);wide(&mut row,at.1);
                    let mut it=walk.active(pair,&first,&second,0.,enabled);
                    let parts=it.by_ref().take(17).collect::<Vec<_>>();
                    row.push(parts.len() as u32);
                    for (u,v) in parts{row.extend([u as u32,v as u32]);}
                    row.push(it.next().is_none() as u32);
                    drop(it);
                    let cold=walk.cold(&index,pair,at,0.);
                    row.push(cold.is_some() as u32);
                    let (x,y)=cold.unwrap_or_default();
                    wide(&mut row,x);wide(&mut row,y);
                    walk.record(&[(9,bound)]);
                    row.push(match walk.rediscovered(pair,&index,0.,&[]){None=>0,Some(false)=>1,Some(true)=>2});
                    emit("ordinary",row);
                }
            }
        }
    }
}
