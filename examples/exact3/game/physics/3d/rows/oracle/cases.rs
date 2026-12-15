// Appended in the solver module of a disposable copy. The two constructors
// below run unchanged from the held-contact tests.
use super::*;

fn emit(label:&str,w:Vec<u32>){
    print!("{label} ");
    for v in w { for byte in v.to_le_bytes() {print!("{byte:02x}");} }
    println!();
}
fn xyz(w:&mut Vec<u32>,v:V){w.extend([v.x,v.y,v.z].map(f32::to_bits));}
fn work(w:&mut Vec<u32>,b:&[Body;2],r:&Row,rp:&RowPoints,roll:Roll,visits:u64){
    let start=w.len();
    for a in b {
        xyz(w,a.p);
        let q=a.rot;
        w.extend([q.x,q.y,q.z,q.w,a.mass.inv_mass].map(f32::to_bits));
        w.extend(a.inertia.map(f32::to_bits));
        xyz(w,a.v);
        xyz(w,a.spin);
    }
    xyz(w,r.n);
    w.push(u32::from_le_bytes(rp.order));
    w.extend(rp.coupling.map(f32::to_bits));
    w.push(rp.support_slop.to_bits());
    w.push(roll.arm.to_bits());
    xyz(w,roll.spent);
    w.push(visits as u32);
    for (i,p) in rp.points.iter().enumerate(){
        xyz(w,r.anchors[0][i]);
        xyz(w,r.anchors[1][i]);
        w.push(r.j[i].to_bits());
        w.extend(r.t[i].map(f32::to_bits));
        for pair in [p.arms,p.wn,p.wt[0],p.wt[1]] { for v in pair {xyz(w,v);} }
        w.push(p.kn.to_bits());
        w.extend(p.kt.map(f32::to_bits));
        w.extend([p.gap.to_bits(),p.closing_gap as u32,p.approach.to_bits(),p.responded as u32]);
    }
    assert_eq!(w.len()-start,216);
}
fn step(op:u32,mut b:[Body;2],mut r:Row,mut rp:RowPoints,mut roll:Roll){
    let c=PhysicsConfig::default();
    let h=1./240.;
    let s=r.coeff.unwrap_or(SoftCoeffs::HARD);
    let mut w=vec![op,r.count as u32,r.joint.is_some() as u32,r.swept as u32,r.thin as u32,
        r.mu.to_bits(),r.depth.to_bits(),r.rest.to_bits(),r.restitution.to_bits(),
        r.coeff.is_some() as u32,s.mass_scale.to_bits(),s.impulse_scale.to_bits(),s.bias_rate.to_bits()];
    for v in r.basis {xyz(&mut w,v);}
    w.extend([h,c.restitution_threshold,c.max_push_out_speed,c.slop].map(f32::to_bits));
    assert_eq!(w.len(),23);
    work(&mut w,&b,&r,&rp,roll,0);
    let mut visits=0;
    match op {
        0=>r.prepare(&mut rp),
        1=>r.refresh(&mut rp,&b,c.slop),
        2=>r.relax_refresh(&mut rp,&b),
        3=>r.capture(&mut rp,&b,h,c.restitution_threshold),
        4=>r.warm(&rp,&mut b),
        5|6=>visits=r.solve_inner(&mut rp,&mut b,c,h,op==6),
        7=>r.bounce(&mut rp,&mut b,c),
        8=>roll.resist(&r,&mut b),
        11=>{
            let p=rp.points[0];
            let [mut a,mut z]=b.map(|v|BodyVel{v:v.v,spin:v.spin});
            visits=bounce_point(&b[0],&b[1],&mut a,&mut z,p.arms,r.n,r.restitution,p.approach,p.kn,p.gap) as u64;
            b[0].v=a.v; b[0].spin=a.spin;
            b[1].v=z.v; b[1].spin=z.spin;
        }
        _=>unreachable!(),
    }
    work(&mut w,&b,&r,&rp,roll,visits);
    w.extend([r.width() as u32,r.bears_load(&rp) as u32]);
    for i in 0..4 {w.push(Row::support_gap(&rp,i).to_bits());}
    let arms=rp.points[0].arms;
    xyz(&mut w,relative(&b[0],&b[1],arms));
    w.push(effective(&b[0],&b[1],arms,r.n,r.basis[0]).to_bits());
    emit(["prepare","refresh","relax_refresh","capture","warm","solve","relax","bounce","resist","unused","unused","impact"][op as usize],w);
}

pub(super) fn run() {
    let c=PhysicsConfig::default();
    for count in 1..=4 {
        for case in 0..7 {
            if case==5 && count!=1 {continue;}
            let mut b=bodies();
            let mu=[0.,10.,0.2,1.,0.5,0.,0.01][case];
            let (mut row,mut points)=contact(&b,count,mu);
            row.restitution=0.75;
            row.depth=0.005;
            row.swept=case%2==0;
            row.thin=case==3;
            if case==1 {row.coeff=None;}
            if case>=3 {row.coeff=Some(SoftCoeffs::compute(c.dt/c.substeps as f32,4.,1.));}
            if case==5 {row.joint=Some(EntityKey::default().to_entity());}
            if case==2 {b[1].p=V::Y*0.1;}
            if case==3 {b[0].p=V::X;}
            if case==4 {row.anchors[0]=[V::X;4];}
            for i in 0..count {
                let p=&mut points.points[i];
                p.responded=i!=2;
                p.approach=if case==4 {f32::INFINITY} else {-2.-c.restitution_threshold};
                if case==2 {p.gap=0.125;}
                if case==3 {p.gap=c.slop;points.support_slop=c.slop;}
                if case==4 {p.kn=0.;p.kt=[1.,1.,1.];}
                if case==6 {p.gap=0.; p.kn=1.;p.kt=[1.,0.,0.];points.coupling=[1.;2];}
                if case>1 {row.j[i]=0.25+i as f32;row.t[i]=[-0.5,0.2];}
            }
            let roll=Roll{arm:0.125,spent:V::new(0.2,0.,0.05)};
            for op in 0..9{
                let mut rp=points;
                if op==0 {rp.order=[3,3,3,3];}
                step(op,b,row,rp,roll);
            }
        }
    }
    for (count,mu) in [(2,0.),(1,10.)] {
        let b=bodies().map(|mut body|{body.v*=1e-20;body.spin*=1e-20;body});
        let (r,mut rp)=contact(&b,count,mu);
        for p in &mut rp.points[..count]{p.kn=1e-20;p.kt=[1e-20,0.,1e-20];}
        rp.coupling[0]=0.;
        step(6,b,r,rp,Roll::default());
    }
    for vn in [-2f32,-1.,0.,1.] {
        for gap in [-1.,0.,0.125,0.25,0.5] {
            for initial in [0f32,-0.5,f32::INFINITY] {
                let mut approach=initial;
                let (mut closing,mut responded)=(false,true);
                let result=capture_point(vn,gap,true,0.125,1.,&mut closing,&mut approach,&mut responded);
                emit("point",vec![9,vn.to_bits(),gap.to_bits(),initial.to_bits(),closing as u32,approach.to_bits(),responded as u32,result as u32]);
            }
        }
    }
    for v in [[3f32,4.],[0.,0.],[-1.,0.],[1e-30,-1e30]] {
        for limit in [0f32,1.,4.99,5.,10.] {
            let mut w=vec![10,v[0].to_bits(),v[1].to_bits(),limit.to_bits()];
            w.extend(disk(v,limit).map(f32::to_bits));
            emit("disk",w);
        }
    }
    for gap in [-0.025,0.,f32::EPSILON,f32::EPSILON.next_up(),0.001,0.2] {
        let b=bodies();
        let (mut r,mut rp)=contact(&b,1,0.4);
        r.restitution=0.5;
        rp.points[0].gap=gap;
        rp.points[0].responded=true;
        rp.points[0].approach= -2.;
        for op in [5,7,11] {step(op,b,r,rp,Roll::default());}
    }
    for op in 4..=8 {
        for (joint,soft) in [(false,false),(true,false),(true,true)] {
            for ids in [[0,1],[1,0],[1,1],[0,2],[2,0],[2,2]] {
                let mut b=bodies();
                let (mut r,mut rp)=contact(&b,1,1.);
                r.ids=ids;
                if joint {r.joint=Some(EntityKey::default().to_entity());}
                if soft {r.coeff=Some(SoftCoeffs::compute(c.dt,4.,1.));}
                let rate=r.coeff.unwrap().bias_rate;
                let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||match op{
                    4=>r.warm(&rp,&mut b),
                    5|6=>{r.solve_inner(&mut rp,&mut b,c,c.dt,op==6);},
                    7=>r.bounce(&mut rp,&mut b,c),
                    _=>Roll::default().resist(&r,&mut b),
                }));
                let code=match result {
                    Ok(())=>0,
                    Err(err)=>{
                        let text=err.downcast_ref::<String>().unwrap();
                        match text.as_str() {
                            "distinct endpoints: IndexOutOfBounds"=>2,
                            "distinct endpoints: OverlappingIndices"=>3,
                            other=>panic!("unexpected error {other}"),
                        }
                    }
                };
                emit("access",vec![12,op,joint as u32,rate.to_bits(),ids[0] as u32,ids[1] as u32,code]);
            }
        }
    }
    let mut seed=0x7f8e9d42u32;
    let mut draw=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed as i32 as f32)/1073741824.};
    for i in 0..48 {
        let mut b=bodies();
        b[1].v=V::new(draw(),draw(),draw());
        b[0].spin=V::new(draw(),draw(),draw());
        let (mut r,mut rp)=contact(&b,i%4+1,draw().abs());
        r.swept=i%3==0;
        r.depth=c.slop;
        r.restitution=draw().abs();
        r.coeff=Some(SoftCoeffs::compute(c.dt,4.,1.));
        for j in 0..r.count {
            r.j[j]=draw().abs();
            r.t[j]=[draw(),draw()];
            rp.points[j].gap=draw()*0.01;
        }
        step(5,b,r,rp,Roll::default());
    }
    for joint in [false,true] {
        for gap in [0.,c.slop,c.slop.next_up(),-1.] {
            let mut b=bodies();
            let (mut r,mut rp)=contact(&b,1,1.);
            r.anchors=[[V::ZERO;4];2];
            b[1].p=V::Y*gap;
            r.swept=true;
            r.restitution=0.;
            r.depth=gap;
            r.j[0]=1.;
            if joint {r.joint=Some(EntityKey::default().to_entity());}
            r.refresh(&mut rp,&b,c.slop);
            for op in [1,2,3,5,6] {step(op,b,r,rp,Roll::default());}
        }
    }
    let mut b=bodies();
    let (mut r,mut rp)=contact(&b,1,0.);
    rp.points[0].gap= -0.;
    r.swept=true;
    b[1].v= -V::Y*10.;
    r.restitution=0.;
    step(3,b,r,rp,Roll::default());
    rp.points[0].gap=0.01;
    step(3,b,r,rp,Roll::default());
    r.restitution=0.75;
    for (kn,responded,approach) in [(0.,true,-10.),(1.,false,-10.),(1.,true,-c.restitution_threshold)] {
        rp.points[0].gap=0.;
        rp.points[0].kn=kn;
        rp.points[0].responded=responded;
        rp.points[0].approach=approach;
        step(7,b,r,rp,Roll::default());
    }
    for body in &mut b { body.inertia=[0.;6]; }
    for seed in [0.,1.] {
        r.j[0]=seed;
        step(8,b,r,rp,Roll{arm:1.,spent:-V::X});
    }
    let mut b=bodies();
    let (mut r,mut rp)=contact(&b,4,1.);
    r.anchors[0][1]=V::X*10.;
    step(0,b,r,rp,Roll::default());
    r.count=2;
    rp.order=[0,1,2,3];
    step(5,b,r,rp,Roll::default());
    r.count=1;
    r.j[0]=f32::from_bits(1);
    r.n= -V::Y;
    b[1].mass.inv_mass=0.5;
    b[1].v= -V::ZERO;
    rp.points[0].gap=0.;
    step(4,b,r,rp,Roll::default());
}
