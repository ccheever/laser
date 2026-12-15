// The bodies below marked %...% are filled with the corresponding spans
// of the original Rust files in the private oracle only.
use exact_game_physics_sources::rigid::PartFeature;
fn compound(solids:&[(u32,assembly::Moment)]) -> Result<Option<MassProps2D>,StepError>{
    %mass%
}
fn auto(reach:f32,solids:Vec<assembly::Moment>,density:f32)->Result<MassProps2D,StepError>{
    use authored::{Mass,finite_vector};
    %scale%
    %auto%
}
fn scale_for(reach:f32)->f32{
    %scale%
    scale
}
fn probes(){
    probe_path();
    let p=V::new;
    for (inverse,angular,centre) in [(0.,0.,V::ZERO),(-1.,2.,V::Y),(1.,-1.,V::X),
        (f32::INFINITY,2.,V::Y),(1.,f32::NAN,V::X),(1.,2.,p(f32::INFINITY,1.)),(1.,2.,V::ONE)] {
        let m=MassProps2D{local_centre:[centre.x,centre.y],inv_mass:inverse,inv_inertia:angular};
        for motion in [Motion::Dynamic,Motion::Kinematic] {
            case!("validate_mass",[centre,inverse,angular,motion==Motion::Dynamic],[authored::validate_mass(m,motion).is_ok()]);
        }
        case!("inertia",[angular],[authored::inertia(m).unwrap()]);
    }
    for (linear,spin) in [(p(-0.,1.),-0.),(p(-1.,2.),0.25),(V::X,4.)] {
        let r=authored::velocity(linear,spin).unwrap();
        case!("velocity",[linear,spin],[true,vec2(r.linear),r.angular]);
    }
    for angle in [-std::f32::consts::PI, -1.,0.,1.,std::f32::consts::PI,4.]{
        let initial=Pose::IDENTITY;
        let v=p(2.,-3.);
        let result=authored::integrate_prescription(initial,v,angle,1.);
        case!("integrate",[initial,v,angle,1f32],[result.is_ok(),result.unwrap_or(initial)]);
    }
    {
        let initial=Pose{rotation:Quat{w:0.99999,..Quat::IDENTITY},..Pose::IDENTITY};
        let out=authored::integrate_prescription(initial,V::X,0.,1.).unwrap();
        case!("integrate",[initial,V::X,0f32,1f32],[true,out]);
        let m=assembly::Moment{area:f32::from_bits(1),centre:V::ZERO,inertia:1.};
        assert!(matches!(compound(&[(0,m)]),Err(StepError::Invalid("nonfinite scalar"))));
        println!(r#"["mass",[[1,0,0,1065353216],1065353216,1065353216,false],[1,0,0,0,0]]"#);
    }
    let mut seed=4127u32;
    for _ in 0..256 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let reach=f32::from_bits(0x20000000+(seed>>2));
        println!("@log2 {} {}", reach.log2().to_bits(),libm::log2f(reach).to_bits());
        case!("mass_scale",[reach],[scale_for(reach)]);
    }
    for reach in [0.,0.125,1.,4.,1e-20,1e20,0.99999994,f32::INFINITY]{
        let scale=scale_for(reach);
        if reach>0. && reach.is_finite(){println!("@log2 {} {}",reach.log2().to_bits(),libm::log2f(reach).to_bits());}
        case!("mass_scale",[reach],[scale]);
        for density in [1f32,2.,f32::MAX]{
            let mut points=Vec::new();
            for (i,(area,centre,inertia)) in [(1.,p(1.,2.),0.5),(2.,p(-3.,1.),1.),(0.,p(0.,0.),0.)].into_iter().enumerate(){
                if i==2 {points.clear();}
                points.push((i as u32,assembly::Moment{area,centre,inertia}));
                let flat:Vec<_>=points.iter().flat_map(|(_,m)|[m.area,m.centre.x,m.centre.y,m.inertia].map(f32::to_bits)).collect();
                for authored in [false,true]{
                    let value=if authored {auto(reach,points.iter().map(|s|s.1).collect(),density)}
                        else {compound(&points).map(|m|m.unwrap())};
                    let (code,m)=match value{
                        Ok(m)=>(0u32,m),
                        Err(StepError::Invalid("nonfinite scalar"))=>(1,Default::default()),
                        Err(StepError::Invalid("body mass properties"|"compound area and inertia"))=>(2,Default::default()),
                        other=>panic!("{other:?}"),
                    };
                    println!(r#"["mass",[{flat:?},{},{},{authored}],{:?}]"#,density.to_bits(),scale.to_bits(),words!(code,vec2(m.local_centre),m.inv_mass,m.inv_inertia));
                }
            }
        }
    }
    let names=[PartFeature{ordinal:7,exposed:true},PartFeature{ordinal:13,exposed:false}];
    for raw in [0,1,2,PartFeature::FACE,u32::MAX]{
        case!("feature",[7u32,13u32,raw],[source_geometry::feature(&names,raw)]);
    }
    for (n,next,old,dist) in [(V::Y,V::X,0f32,-1f32),(V::X,V::Y,-1.,1.),(V::Y,V::Y,0.,1e-5),(V::Y,V::Y,0.,2e-5)]{
        let choice=if %distinct% {if dist<old {1u32}else{0}} else {2};
        case!("merge_choice",[n,next,old,dist],[choice]);
    }
    for first in [1u32,2] {
        for second in [1u32,2] {
            for normal in [V::X,V::Y,-V::Y]{
                let corners=[p(-1.,1.),p(0.,1.),p(1.,1.),p(-2.,2.)];
                let mut p=Patch{n:normal,count:first as usize,..Default::default()};
                let mut next=Patch{count:second as usize,..Default::default()};
                for i in 0..2{
                    p.points[i].a=corners[i];next.points[i].a=corners[i+2];
                }
                { %extremes% }
                let index=|point:V|corners.iter().position(|&v|v==point).unwrap() as u32;
                case!("extremes",[normal,corners[0],corners[1],corners[2],corners[3],first,second],
                    [index(p.points[0].a),index(p.points[1].a),p.count as u32]);
            }
        }
    }
    for limit in [0,63,64,255,256,263,264,265] {
        let l=Limits{max_scratch_bytes:limit,..Default::default()};
        for (used,sweeps,rows,rolls) in [(0,1,1,1),(1,1,1,1),(0,u64::MAX,0,0)]{
            let outcome=(|| -> Result<u64,StepError>{
                let bytes=l.scratch_bytes(used,sweeps,64)?;
                let bytes=l.scratch_bytes(bytes,rows,192)?;
                l.scratch_bytes(bytes,rolls,8)
            })();
            let (status,amount)=match outcome{
                Ok(n)=>(0u32,n),Err(StepError::Overflow("scratch bytes"))=>(1,0),
                Err(StepError::Capacity{required,..})=>(2,required),
                _=>unreachable!(),
            };
            case!("charge",[limit,used,sweeps,rows,rolls],[status,amount]);
        }
    }
    for (current,remove,insert,limit) in [(0u64,0,0,0u64),(4,4,1,0),(4,5,3,7),(u64::MAX,0,1,u64::MAX),(8,1,1,8),(8,1,2,8)]{
        let result=current.checked_sub(remove).and_then(|n|n.checked_add(insert));
        let status=match result {None=>1u32,Some(n) if capacity("max_manifolds",n,limit).is_err()=>2,_=>0};
        case!("cardinality",[current,remove,insert,limit],[status,result.unwrap_or(0)]);
    }
    for was in [false,true]{for present in [false,true]{for discontinuous in [false,true]{
        let action=if was && present && discontinuous {3u32} else if was!=present {
            if present {1} else {2}
        } else {0};
        case!("observation",[was,present,discontinuous],[action]);
    }}}
    for bits in [0u32,1,2,3,6,10,18,32,48,52,56,112,176,255] {
        let [marked,selected,ma,mb,sa,sb,da,db]=std::array::from_fn(|i|bits&(1<<i)!=0);
        let active=marked || selected && (ma || mb);
        let solid=sa && sb;
        let mechanical=solid && (da || db);
        let blocking=mechanical || solid && (ma || mb);
        case!("pair_flags",[marked,selected,ma,mb,sa,sb,da,db],[active,mechanical,blocking]);
    }
    for centre in [V::ZERO,p(100000.,-0.5)]{
        for swept in [true,false] {
            let (radius,shift,core,point,normal,rot)=(0.5,V::X,V::Y,V::ONE,-V::X,p(0.6,0.8));
            let far=centre.x.abs().max(centre.y.abs())*f32::EPSILON;
            let arm=if swept && radius!=0. && far>1e-3*radius {core-(centre-shift)} else {(point-(centre-shift))+normal*radius};
            case!("anchor",[swept,radius,centre,shift,core,point,normal,rot],[unrotate(rot,arm)]);
        }
    }
    let over=V::new(2.,1.);
    assert!(check_vec2(over*f32::MAX+tangent_2d(over)*1.5).is_err());
    case!("seed",[over,f32::MAX,1.5f32,V::X,0.5f32],[false,V::ZERO]);
    for normal in [V::X,V::Y,-V::X,p(0.6,0.8)]{
        let old=V::X;
        let mu=0.5;
        let impulse=check_vec2(old*2.+tangent_2d(old)*1.5).unwrap();
        let j=impulse.dot(normal).max(0.);
        let t=clamp_ordered(impulse.dot(tangent_2d(normal)),-mu*j,mu*j);
        case!("seed",[old,2f32,1.5f32,normal,mu],[true,j,t]);
    }
}
fn probe_path(){
    let base=Pose{translation:Vec3::new(2.,3.,-1.),rotation:Quat::from_axis_angle(Vec3::Z,0.32),..Pose::IDENTITY};
    for p in [Pose::IDENTITY,Pose{translation:Vec3::X,rotation:Quat::from_axis_angle(Vec3::Z,-0.25),..Pose::IDENTITY},
        Pose{translation:Vec3::new(-0.,1.,0.),rotation:Quat{w:-1.,..Quat::IDENTITY},..Pose::IDENTITY},
        Pose{scale:Vec3::ZERO,..Pose::IDENTITY},Pose{translation:Vec3::new(f32::INFINITY,0.,0.),..Pose::IDENTITY},
        Pose{rotation:Quat{x:f32::NAN,..Quat::IDENTITY},..Pose::IDENTITY}] {
        for up in [true,false] {
            for (prior,rigid,parent) in [(0u32,false,true),(3,false,true),(0,true,true),(3,true,true),(0,false,false),(2,false,false)] {
                let (action,status,pose)=if up && rigid {(0u32,prior,base)}
                    else if rigid || up && !parent {(2,0,Pose::IDENTITY)}
                    else if prior!=0 {(1,prior,base)}
                    else {match planar(p) {
                        Ok(q)=>(1,0,if up {q.compose(base)} else {base.compose(q)}),
                        Err(StepError::Invalid("nonfinite scalar"))=>(1,1,Pose::IDENTITY),
                        Err(StepError::Invalid("quaternion"))=>(1,2,Pose::IDENTITY),
                        Err(StepError::Invalid("rigid pose"))=>(1,3,Pose::IDENTITY),
                        _=>unreachable!(),
                    }};
                case!("path",[1u32,prior,base,p,up,rigid,parent],[action,status,pose]);
            }
        }
    }
    for local in [base,Pose::IDENTITY] {
        for offset in [V::ZERO,V::X,V::new(2.,-3.)] {
            let centre=V::new(-0.5,2.);
            let answer=xy(local.translation)+rotate(basis(local.rotation),offset+centre);
            case!("centroid",[local,offset,centre],[answer]);
        }
    }
    for keys in [vec![],vec![0],vec![1],vec![3,2,0,1],vec![0,1,2,3],vec![1,0,2],vec![3,1,2,0,4]]{
        for variant in 0..3 {
            let mut solids:Vec<_>=keys.iter().map(|&key|{
                let x=[1e9,1.,-1e9,1.25,-0.5][key as usize];
                let area=if variant==1{0.}else{1.};
                let centre=if variant==2{V::new(f32::INFINITY,0.)}else{V::new(x,-2.)};
                (key,assembly::Moment{area,centre,inertia:2.})
            }).collect();
            let src:Vec<u32>=solids.iter().flat_map(|(k,m)|[*k,m.area.to_bits(),m.centre.x.to_bits(),m.centre.y.to_bits(),m.inertia.to_bits()]).collect();
            let (status,m)=if !solids.iter().any(|s|s.0!=0){(3u32,MassProps2D::default())}
                else {
                    sort_by_key(&mut solids,|s|s.0);
                    match compound(&solids) {
                        Ok(Some(m))=>(0,m),
                        Err(StepError::Invalid("compound area and inertia"))=>(2,Default::default()),
                        Err(StepError::Invalid("nonfinite scalar"))=>(1,Default::default()),
                        _=>unreachable!()
                    }
                };
            let n=src.len();
            println!(r#"["compound",[0,{src:?},{n},{n}],{:?}]"#,words!(status,vec2(m.local_centre),m.inv_mass,m.inv_inertia));
        }
    }
}
