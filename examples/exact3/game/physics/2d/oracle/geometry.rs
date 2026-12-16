pub(super) fn probe_geometry(){
    query_guards();
    let p=V::new;
    let origin=p(4.,-0.5);
    let rot=p(0.6,0.8);
    let square=include!(concat!(env!("S"),"/square.rs"));
    for (i,points) in [
        vec![],vec![p(1.,2.)],vec![p(1.,-2.),p(1.,2.)],
        square.map(vec2).to_vec(),vec![p(1.,0.),p(2.,0.),p(3.,0.)],
        vec![p(-2.,0.),p(-1.,0.),p(0.,1.),p(1.,1.),p(2.,0.)]
    ].into_iter().enumerate(){
        let chain=i==5;
        let radius=if i==1 || i==2 { 0.125 } else { 0. };
        let g=Geometry{sealed:Some(points.clone().into()),chain,radius,..Default::default()};
        let words:Vec<_>=points.iter().flat_map(|v|[v.x.to_bits(),v.y.to_bits()]).collect();
        case!("parts",[points.len() as u32,chain],[g.len() as u32]);
        for j in 0..g.len() {
            let h=g.part(j);
            let start=if chain {j+1} else {0};
            case!("part",[points.len() as u32,chain,j as u32,false,false],[start as u32,h.v.len() as u32,h.exposed[0],h.exposed[1]]);
            let q=h.query_core(space(origin),rot);
            let hull:Vec<_>=h.v.iter().flat_map(|v|[v.x.to_bits(),v.y.to_bits()]).collect();
            for at in 0..=q.vertices.len(){
                let world=q.vertices.get(at);
                let [x,y,_]=world.map_or([0.;3],|v|v.0);
                let next=at+usize::from(world.is_some());
                println!(r#"["query_vertex",[{hull:?},{at},{},{},{},{}],{:?}]"#,
                    origin.x.to_bits(),origin.y.to_bits(),rot.x.to_bits(),rot.y.to_bits(),
                    words!(next as u32,world.is_some(),x,y));
            }
            for (&v,world) in h.v.iter().zip(q.vertices) {
                case!("query_point",[origin,rot,v],[world.0[0],world.0[1]]);
            }
        }
        for scale in [0.5f32,1.,16.] {
            let m=g.moment(scale);
            let present=m.is_some();
            let m=m.unwrap_or_default();
            println!(r#"["moment",[{words:?},{chain},{},{}],{:?}]"#,radius.to_bits(),scale.to_bits(),words!(present,m.area,m.centre,m.inertia));
        }
        let t=g.turn(origin);
        println!(r#"["turn",[{words:?},{},{}],[{}]]"#,origin.x.to_bits(),origin.y.to_bits(),t.to_bits());
        let b=g.bounds(0.125);
        println!(r#"["bounds",[{words:?},{}],{:?}]"#,(radius+0.125f32).to_bits(),words!(xy(b.min),xy(b.max)));
        let body=Body{pose:Pose{translation:space(origin),..Pose::IDENTITY},rot,..Default::default()};
        let placed=g.placed(&body);
        for (&v,&world) in points.iter().zip(placed.vertices()) {
            case!("place",[origin,rot,v],[world]);
            case!("closest",[v,V::ZERO,V::X],[closest(v,V::ZERO,V::X)]);
        }
    }
    case!("closest",[origin,rot,rot],[closest(origin,rot,rot)]);
}

fn hull_words(h:&Hull)->Vec<u64>{
    use super::Words;
    let [a,b]=h.ghosts.unwrap_or_default();
    words!(h.radius,h.axis.is_some(),h.axis.unwrap_or_default(),h.ghosts.is_some(),a,b,h.exposed[0],h.exposed[1])
}

fn witness_words(w:Witness)->Vec<u64>{
    use super::Words;
    words!(w.a,w.b,w.core[0],w.reach[0],w.feature[0],w.core[1],w.reach[1],w.feature[1])
}

fn patch_words(p:Patch)->Vec<u64>{
    use super::Words;
    [words!(p.n),witness_words(p.points[0]),witness_words(p.points[1]),
        words!(p.count as u32,p.lower_bound.is_some(),p.lower_bound.unwrap_or_default())].concat()
}

pub(super) fn probe_hulls(){
    use super::Words;
    let p=V::new;
    let square=include!(concat!(env!("S"),"/square.rs"));
    let shapes=[
        vec![V::ZERO],
        vec![p(-1.,0.),p(1.,0.)],
        vec![p(-1.,0.),p(1.,0.005)],
        vec![p(0.,-1.),p(0.,1.)],
        square.map(vec2).to_vec(),
        vec![p(-0.5,0.),p(0.5,0.),p(0.,0.5)],
        vec![p(-1.,0.),p(1.,0.)],
        vec![p(-1.,-1.),p(1.,-1.),p(1.,1.),p(-1.,1.)],
    ];
    fn hull(i:usize,v:&[V])->Hull<'_>{
        Hull{v,radius:if i<4 {0.25} else {0.},axis:(i==4 || i==7).then_some(V::X),
            ghosts:(i==6).then(||[v[0]-V::X,v[1]+V::X]),exposed:[true,true]}
    }
    let bits=|v:&[V]|v.iter().flat_map(|p|[p.x.to_bits(),p.y.to_bits()]).collect::<Vec<_>>();
    for (i,x) in shapes.iter().enumerate(){
        let a=hull(i,x);
        let u=bits(x);
        for n in [V::X,-V::X,V::Y,p(0.6,0.8),V::ZERO]{
            println!(r#"["support",[{u:?},{},{}],[{}]]"#,n.x.to_bits(),n.y.to_bits(),a.support(n));
        }
        for (j,y) in shapes.iter().enumerate(){
            for k in 0..(if i==6 || j==6 {4}else{2}) {
                let delta=[p(0.05,-0.125),p(0.2,0.5),p(1.05,0.08),p(-1.5,-0.1)][k];
                let moved=y.iter().map(|&v|v+delta).collect::<Vec<_>>();
                let b=hull(j,&moved);
                let last=if k==0 {V::ZERO} else {V::Y};
                let params=[hull_words(&a),hull_words(&b),words!(last)].concat();
                let params=params.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
                let z=bits(&moved);
                println!(r#"["patch",[{u:?},{z:?},{params}],{:?}]"#,patch_words(patch(&a,&b,last)));
                if i==6 || j==6 {
                    println!(r#"["sweep_patch",[{u:?},{z:?},{params}],{:?}]"#,patch_words(sweep_patch(&a,&b,last)));
                    let flip=i!=6;
                    let (segment,other,first,second)=if flip {(&b,&a,&z,&u)} else {(&a,&b,&u,&z)};
                    let extra=[hull_words(segment),hull_words(other),words!(last)].concat();
                    let extra=extra.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
                    let swept=k%2==1;
                    let answer=obstacle(&a,&b,last,flip as usize,swept);
                    println!(r#"["obstacle",[{first:?},{second:?},{extra},{flip},{swept}],{:?}]"#,patch_words(answer));
                }
            }
        }
    }
    // A closed disc against the first endpoint. Place each of the three
    // directions of the corner cone exactly on the f32 tolerance.
    let edge=[p(-1.,0.),p(1.,0.)];
    for (delta,ghost) in [
        (p(-0.5,-1e-6),V::Y),
        (p(-0.5,0.),p(-2e-6,1.)),
        (p(-0.5,0.),p(2e-6,1.)),
        (p(-0.5,0.000001),-V::Y),
    ]{
        let a=Hull{ghosts:Some([edge[0]+ghost,V::X*2.]),..hull(6,&edge)};
        let disc=[edge[0]+delta];
        let b=hull(0,&disc);
        let params=[hull_words(&a),hull_words(&b),words!(V::Y)].concat();
        let params=params.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
        let answer=obstacle(&a,&b,V::Y,0,false);
        println!(r#"["obstacle",[{:?},{:?},{params},false,false],{:?}]"#,bits(&edge),bits(&disc),patch_words(answer));
    }
    // R4-1. Exercise each endpoint, the two adjacent floats and signed
    // zero. Keep a vertical core behind the segment with a live last normal.
    let line=[V::ZERO,V::X];
    for prev in [p(-1.,0.),V::Y,p(0.,-1.),V::ONE] {
        let a=Hull{ghosts:Some([prev,p(2.,0.)]),..hull(6,&line)};
        let u=bits(&line);
        for x in [0.,-0.,0f32.next_down(),0f32.next_up(),1.,1f32.next_down(),1f32.next_up()] {
            let points=[p(x,-1.),p(x,-2.)];
            let b=Hull{radius:0.,..hull(1,&points)};
            let z=bits(&points);
            let params=[hull_words(&a),hull_words(&b),words!(V::Y)].concat();
            let params=params.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
            println!(r#"["patch",[{u:?},{z:?},{params}],{:?}]"#,patch_words(patch(&a,&b,V::Y)));
            println!(r#"["sweep_patch",[{u:?},{z:?},{params}],{:?}]"#,patch_words(sweep_patch(&a,&b,V::Y)));
            println!(r#"["cover",[{u:?},{z:?},0],[{}]]"#,u8::from(a.covers(&b)));
        }
    }
    let a=hull(6,&line);
    for (point,radius) in [(V::X,f32::NAN),(p(f32::NAN,0.),0.),(p(f32::INFINITY,0.),f32::INFINITY)] {
        let other=[point];
        let b=Hull{radius,..hull(0,&other)};
        println!(r#"["cover",[{:?},{:?},{}],[{}]]"#,bits(&line),bits(&other),radius.to_bits(),u8::from(a.covers(&b)));
    }
    // Use the private Rust axis search itself, including its first-wins ties.
    for (i,x) in shapes.iter().enumerate(){
        let a=hull(i,x);
        for (j,y) in shapes.iter().enumerate(){
            let moved=y.iter().map(|&v|v+p(1.25,-0.375)).collect::<Vec<_>>();
            let b=hull(j,&moved);
            for first in [V::ZERO,V::Y,p(-0.6,0.8)]{
                let args=words!(a.radius,b.radius,first).iter().map(u64::to_string).collect::<Vec<_>>().join(",");
                let axis=a.separating_axis(&b,first);
                println!(r#"["separating_axis",[{:?},{:?},{args}],{:?}]"#,bits(x),bits(&moved),words!(axis));
            }
        }
    }

}

fn query_guards(){
    use exact_game_core::{Game,Identity,Input,Sim};
    struct Scene;
    impl Game for Scene {
        type Args=();
        fn registration()->Registration{register(Registration::new())}
        fn setup(w:&mut World,_:&()){initialize(w,None);allowed(w);}
        fn tick(_:&mut World,_:&Input,_:&()){}
    }
    let _sim=Sim::new::<Scene>((),0,Identity::default()).unwrap();
    fn allowed(w:&World){
    for source in [ShapeSource::terrain(0),ShapeSource::convex(0),
                   ShapeSource::Primitive(exact_game_collide::Shape::Box{half:Vec3::ONE})]{
        let (sealed,table)=match source {ShapeSource::Sealed(r)=>(true,r.table_kind),_=>(false,0)};
        let result=query_shapes::cast_shape(w,source,Pose::IDENTITY);
        let allowed=!matches!(result,Err(StepError::Invalid("convex query shape")));
        case!("query_allowed",[sealed,table],[allowed]);
    }
    }
    for (x,y) in [(1.,-0.),(f64::NAN,0.),(0.,f64::INFINITY),(f64::NEG_INFINITY,1.),(1.,f64::NAN),(f64::MAX,f64::MIN)]{
        let point=exact_game_physics_core::query::geometry::Point([x,y,0.]);
        case!("query_finite",[x,y],[point.0.iter().all(|v|v.is_finite())]);
    }
}
