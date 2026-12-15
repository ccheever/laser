pub(super) fn probe_geometry(){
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
