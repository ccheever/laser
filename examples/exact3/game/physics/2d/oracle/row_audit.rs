// Compiled alongside the unmodified private methods. Each call here starts
// from independent endpoint values, including nonfinite values.
fn audit_transition(op:u32, mut r:Row, mut b:[Body;2], relax:bool) {
    let c=PhysicsConfig::default();
    let h=c.dt/c.substeps as f32;
    let start=true;
    let old=Constraint(r,false);
    let [a,z]=b;
    match op {
        0=>r.refresh(&b,c.slop,start),
        1=>r.capture(&b,h,c.restitution_threshold),
        2=>r.warm(&mut b),
        3=>r.solve_inner(&mut b,c,h,relax),
        4=>r.bounce(&mut b,c),
        _=>unreachable!(),
    }
    case!("update",[op,old,c.max_push_out_speed,c.restitution_threshold,c.slop,h,relax,start,
        a.p,a.rot,Endpoint(a),z.p,z.rot,Endpoint(z)],
        [Constraint(r,true),b[0].v,b[0].spin,b[1].v,b[1].spin]);
}
fn audit_normal(diag:V,off:f32,rhs:V,old:V,on:[bool;2],joint:bool) {
    let a=Axis{diag,off,..Default::default()};
    case!("normal",[diag,off,rhs,old,on[0],on[1],joint],[a.normal(rhs,old,on,joint)]);
}
fn audit_capture(vn:f32,gap:f32,rate:f32,swept:bool,h:f32,threshold:f32) {
    let (mut close,mut next,mut hit)=(false,rate,true);
    let bounce=row::capture_point_2d(vn,gap,swept,h,threshold,&mut close,&mut next,&mut hit);
    case!("capture",[vn,gap,swept,h,threshold,rate,true],[close,next,hit,bounce]);
}
fn audit_pair(m:f32,v:f32)->([Body;2],Row){
    let mut a=Body::default();
    a.rot=V::X;
    a.mass.inv_mass=m;
    let mut b=a;
    b.v=V::new(v,0.);
    let mut r=Row{ids:[0,1],n:V::X,count:2,mu:0.4,t:V::new(0.3,0.),anchors:[[V::Y,-V::Y];2],
        ..Default::default()};
    r.refresh(&[a,b],PhysicsConfig::default().slop,true);
    ([a,b],r)
}
fn audit_regressions(){
    for v in [f32::from_bits(1),f32::from_bits(2),1e-40,1e-30] {
        for m in [1.,2.] {
            let (pair,mut r)=audit_pair(m,v);
            for t in [0.3,-0.3] {
                r.t.x=t;
                audit_transition(3,r,pair,false);
            }
        }
    }
    audit_normal(V::new(1.,2.),0.,V::new(0.,-0.),V::new(0.5,-0.),[false,true],false);
    for x in [0.,-0.,f32::NAN,f32::INFINITY,f32::NEG_INFINITY] {
        for y in [-0.,0.,f32::NAN] {
            audit_capture(x,0.,y,true,1.,1.);
        }
    }
    audit_normal(V::new(f32::INFINITY,1.),0.,V::new(f32::INFINITY,1.),V::ZERO,[true;2],true);
    for off in [0.99999,0.999995,0.999996,0.999997,0.999998,0.999999,0.9999995,0.9999996,1.]{
        for rhs in [V::ONE,V::X,V::Y,V::new(-0.5,0.25)] {
            audit_normal(V::ONE,off,rhs,V::new(0.5,0.125),[true;2],false);
        }
    }
    for v in [-1.,0.,0.25,1.] {
        let (mut pair,mut r)=audit_pair(0.,v);
        r.j=V::ONE;
        for vy in [-1.,0.,1.,2.] {
            pair[1].v.y=vy;
            audit_transition(3,r,pair,false);
        }
    }
    // If one position is unordered, the other still sets the spacing.
    for (x,y) in [(8.,f32::NAN),(f32::NAN,8.),(f32::MAX,1.),(1.,f32::MAX)] {
        let (mut pair,mut row)=audit_pair(0.5,-1.);
        pair[0].p=V::new(x,0.);
        pair[1].p=V::new(y,0.);
        row.responded=[true,true];
        row.approach=[-4.,-3.];
        row.restitution=0.5;
        row.geometric_gap=V::new(f32::EPSILON*2.,f32::EPSILON*8.);
        audit_transition(4,row,pair,false);
    }
    let (mut pair,mut r)=audit_pair(0.5,0.25);
    pair[0].v.y=-0.625;
    r.t=V::new(-0.5,0.);
    r.gap.x=f32::NAN;
    audit_transition(2,r,pair,false);
    r.gap=V::ZERO;
    r.approach=[f32::NAN,-2.];
    r.responded=[true,true];
    audit_transition(1,r,pair,false);
    audit_transition(4,r,pair,false);
    r.joint=Some(EntityKey::default().to_entity());
    r.j.x=f32::NAN;
    audit_transition(3,r,pair,false);
    // 3*0.7 rounds below 0.3*7, but 0.3*(7/3) equals 0.7.
    // This takes the equality arm of the first single-axis fallback.
    audit_normal(V::new(3.,1.),0.3,V::new(7.,0.7),V::ZERO,[true;2],false);
    // Mid-step refresh must preserve the starting contact decision.
    let (x,y,o)=(V::X,V::Y,V::ZERO);
    let slop=PhysicsConfig::default().slop;
    for (swept,initial) in [(true,false),(false,true)] {
        let mut touch=initial;
        let (gap,geom,n,t)=row::refresh_contact_axes([[y,-y],[y,-y]],[0.;2],o,x,x*slop,x,x,-y,
            1.,0.,0.5,2,swept,false,slop,false,&mut touch,[false;2]);
        case!("refresh",[y,-y,y,-y,o,o,x,x*slop,x,x,-y,1f32,0f32,0.5f32,2u32,swept,false,slop,false,initial,false,false,false,0f32],
            [x,gap,geom,n,t,touch]);
    }
    for count in [1,2] {
        r.count=count;
        r.coeff=Some(SoftCoeffs{bias_rate:f32::NAN,..SoftCoeffs::HARD});
        audit_transition(3,r,pair,false);
    }
    single_mass_cases();
    sparse_cases();
    target_cases();
    bias_and_noop_cases();
    signed_ties();
}

// Scalar fallback has its own effective mass guard, independent of friction.
fn single_mass_cases(){
    for mass in [0.,-0.,f32::from_bits(1),-f32::from_bits(1),1.] {
        for joint in [false,true] {
            let (pair,mut r)=audit_pair(0.5,0.25);
            r.count=1;
            r.normal.diag.x=mass;
            r.j.x=0.5;
            if joint {r.joint=Some(EntityKey::default().to_entity());}
            for relax in [false,true] { audit_transition(3,r,pair,relax); }
        }
    }
}

// Generated native supplement. Retain the individual edge cases above on
// all targets and exercise the Cartesian products without a huge K module.
pub(super) fn audit_matrix(){
    let values=[0.,-0.,1.,-1.,0.25,-0.25,f32::from_bits(1),f32::from_bits(2),
        f32::MIN_POSITIVE,f32::MAX,f32::INFINITY,f32::NEG_INFINITY,f32::NAN];
    for x in values {
        for y in values {
            for z in values {
                for joint in [false,true] {
                    for on in [[false,true],[true,false],[true,true]] {
                        audit_normal(V::new(x,2.),z,V::new(y,x),V::new(0.5,-0.),on,joint);
                        audit_normal(V::new(1.,2.),x,V::new(y,z),V::new(x,y),on,joint);
                    }
                }
                for swept in [true,false] {audit_capture(x,y,z,swept,0.5,0.25);}
            }
        }
        for count in [0,1,2] {
            for swept in [true,false] {
                for joint in [true,false] {
                    let (mut pair,mut base)=audit_pair(0.5,0.25);
                    pair[1].v.y=-0.125;
                    base.count=count;
                    base.swept=swept;
                    base.j=V::new(0.5,0.25);
                    base.t=V::new(-0.5,0.125);
                    base.restitution=0.5;
                    base.approach=[-2.,-1.5];
                    base.responded=[true,true];
                    if joint {base.joint=Some(EntityKey::default().to_entity());}
                    for field in 0..22 {
                        let (mut b,mut r)=(pair,base);
                        match field {
                            0=>r.gap.x=x,1=>r.gap.y=x,2=>r.j.x=x,3=>r.t.y=x,
                            4=>r.normal.diag.x=x,5=>r.normal.off=x,6=>r.tangent.diag.y=x,
                            7=>r.geometric_gap.x=x,8=>r.approach[0]=x,9=>r.approach[1]=x,
                            10=>b[0].v.x=x,11=>b[1].spin=x,12=>b[0].p.y=x,
                            13=>r.depth=x,14=>r.mu=x,15=>r.restitution=x,
                            16=>r.coeff=Some(SoftCoeffs{bias_rate:x,..SoftCoeffs::HARD}),
                            17=>r.normal.arm[0].x=x,18=>r.tangent.off=x,19=>r.j.y=x,
                            20=>r.n.x=x,_=>b[1].mass.inv_mass=x,
                        }
                        for op in 0..=4 {audit_transition(op,r,b,false);}
                        audit_transition(3,r,b,true);
                    }
                }
            }
        }
    }
}

// A sparse loan uses body-array order. Exercise both row orientations,
// a non-contiguous pair and both endpoints borrowing the same body.
fn sparse_cases(){
    let c=PhysicsConfig::default();
    let h=c.dt/c.substeps as f32;
    let (pair,base)=audit_pair(0.5,-0.75);
    for ids in [[0usize,3usize],[3,0],[2,2],[3,1]] {
        let mut bodies=[Body::default();4];
        bodies[ids[0]]=pair[0];
        bodies[ids[1]]=pair[1];
        let mut r=base;
        r.normal.arm[0].x=0.5;
        bodies[ids[0]].mass.inv_inertia=0.5;
        bodies[ids[0]].spin=0.75;
        r.ids=ids;
        r.j=V::new(0.5,0.25);
        r.t=V::new(0.1,-0.125);
        r.restitution=0.75;
        r.approach=[-3.,-2.];
        r.responded=[true,true];
        let mut indices=ids;
        indices.sort();
        let [lo,hi]=indices;
        case!("targets",[0u32,Constraint(r,false),false],[true,lo as u32,hi as u32]);
        for op in 0..=5u32 {
            let mut b=bodies;
            let mut t=r;
            let [a,z]=ids.map(|i|b[i]);
            match op {
                0=>t.refresh(&b,c.slop,true),
                1=>t.capture(&b,h,c.restitution_threshold),
                2=>t.warm(&mut b),
                3=>t.solve_inner(&mut b,c,h,false),
                4=>t.bounce(&mut b,c),
                5=>t.apply(&mut b,r.j,r.t),
                _=>unreachable!(),
            }
            let [u,v]=ids.map(|i|b[i]);
            case!("update",[op,Constraint(r,false),c.max_push_out_speed,c.restitution_threshold,c.slop,h,false,true,
                a.p,a.rot,Endpoint(a),z.p,z.rot,Endpoint(z)],
                [Constraint(t,true),u.v,u.spin,v.v,v.spin]);
            let (l,higher)=(bodies[lo],bodies[hi]);
            case!("window",[op,Constraint(r,false),c.max_push_out_speed,c.restitution_threshold,c.slop,h,false,true,
                l.p,l.rot,Endpoint(l),higher.p,higher.rot,Endpoint(higher)],
                [Constraint(t,true),b[lo].v,b[lo].spin,b[hi].v,b[hi].spin]);
        }
    }
}

// An empty body slice distinguishes a true early return from a no-op
// after an indexed read. Restore the original hook after these probes.
fn target_cases(){
    let c=PhysicsConfig::default();
    let h=c.dt/c.substeps as f32;
    let (_,base)=audit_pair(0.5,-1.);
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    for joint in [true,false] {
        for rate in [None,Some(0.),Some(f32::from_bits(1)),Some(f32::NAN),Some(-1.)] {
            let mut row=base;
            if joint {row.joint=Some(EntityKey::default().to_entity());}
            row.coeff=rate.map(|bias_rate|SoftCoeffs{bias_rate,..SoftCoeffs::HARD});
            for relax in [false,true] {
                for op in [2u32,3,4] {
                    let read=std::panic::catch_unwind(||{
                        let mut t=row;
                        match op {
                            2=>t.warm(&mut []),
                            3=>t.solve_inner(&mut [],c,h,relax),
                            _=>t.bounce(&mut [],c),
                        }
                    }).is_err();
                    case!("targets",[op,Constraint(row,false),relax],[read,0u32,1u32]);
                }
            }
        }
    }
    std::panic::set_hook(hook);
}

// A closed row may have a positive gap + depth. Its bias is still
// capped at zero. A zero impulse return preserves the old zero signs.
fn bias_and_noop_cases(){
    let (pair,mut r)=audit_pair(0.5,-1.);
    r.count=1;
    r.gap.x= -0.25;
    r.coeff=Some(SoftCoeffs{bias_rate:8.,..SoftCoeffs::HARD});
    r.j.x=0.25;
    for d in [0.25f32.next_down(),0.25,0.25f32.next_up(),0.5,f32::NAN] {
        r.depth=d;
        audit_transition(3,r,pair,false);
    }
    for speed in [1.,0.,-1.] {
        let (pair,mut t)=audit_pair(0.5,speed);
        t.count=1;
        t.t=V::new(-0.,-0.);
        for held in [-0.,0.,f32::from_bits(1)] {
            t.j.x=held;
            audit_transition(3,t,pair,false);
        }
    }
}

// R3-1. Force both signs of zero through the private point operation,
// the two-point row and a loan that aliases a single endpoint.
fn signed_ties(){
    for vn in [0.,-0.] {
        for rate in [0.,-0.] {
            for gap in [0.,-0.,-1.] {
                audit_capture(vn,gap,rate,true,1.,1.);
            }
        }
    }
    let (pair,mut row)=audit_pair(0.5,0.);
    row.geometric_gap=V::ZERO;
    for rate in [-0.,0.] {
        row.approach=[rate;2];
        audit_transition(1,row,pair,false);
    }
    let c=PhysicsConfig::default();
    let h=c.dt/c.substeps as f32;
    for i in [0,1] {
        let mut b=pair;
        b[i].v.x=-0.;
        b[i].spin=-0.5;
        b[i].mass.inv_inertia=2.;
        row.ids=[i,i];
        row.approach=[-0.;2];
        let a=b[i];
        let old=Constraint(row,false);
        row.capture(&b,h,c.restitution_threshold);
        case!("window",[1u32,old,c.max_push_out_speed,c.restitution_threshold,c.slop,h,false,true,
            a.p,a.rot,Endpoint(a),a.p,a.rot,Endpoint(a)],
            [Constraint(row,true),a.v,a.spin,a.v,a.spin]);
    }
    for depth in [-0.,0.] {
        for swept in [true,false] {
            for count in [1,2] {
                let (mut b,mut r)=audit_pair(0.5,-0.);
                for body in &mut b {body.v=V::new(-0.,-0.);}
                r.depth=depth;
                r.gap=V::new(-0.,-0.);
                r.j.y=-0.;
                r.swept=swept;
                r.count=count;
                r.coeff=Some(SoftCoeffs::compute(h,6.,0.75));
                audit_transition(3,r,b,false);
            }
        }
    }
}
