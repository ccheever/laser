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
fn input(w:&mut Vec<u32>,r:&Row,rp:&RowPoints,b:&[Body],c:PhysicsConfig,h:f32){
    let s=r.coeff.unwrap_or(SoftCoeffs::HARD);
    w.extend([0,r.count as u32,0,r.swept as u32,r.thin as u32,
        r.mu.to_bits(),r.depth.to_bits(),r.rest.to_bits(),r.restitution.to_bits(),
        r.coeff.is_some() as u32,s.mass_scale.to_bits(),s.impulse_scale.to_bits(),s.bias_rate.to_bits()]);
    for v in r.basis {xyz(w,v);}
    w.extend([h,c.restitution_threshold,c.max_push_out_speed,c.slop].map(f32::to_bits));
    work(w,&r.ids.map(|i|b[i]),r,rp,Roll::default(),0);
}
fn pass(mut rows:Vec<Row>, points:&[RowPoints],b:&[Body],op:u32,speed:f32) {
    let (c,h)=(PhysicsConfig::default(),1f32/240.);
    let mut data=vec![rows.len() as u32,op,speed.to_bits(),h.to_bits(),c.restitution_threshold.to_bits(),c.max_push_out_speed.to_bits(),c.slop.to_bits()];
    let group:Vec<_>=(0..rows.len()).collect();
    for (k,r) in rows.iter_mut().enumerate() {
        r.key.low_subshape=(k+1) as _;
        input(&mut data,r,&points[k],b,c,h);
    }
    let mut p=lanes::Pack::default();
    let mut a=lanes::PackAux::default();
    let prepared=op!=0 && p.prepare_four(&mut a,&rows,&group,points,b,c.slop);
    if !prepared {p.fill(&mut a,&rows,&group,points,b);}
    let mut v:Vec<_>=b.iter().map(|x|BodyVel{v:x.v,spin:x.spin}).collect();
    let mut visits=0;
    let mut bounce=false;
    match op {
        0|1=>{},
        2=>{
            let poses:Vec<_>=b.iter().map(|x|BodyPose{p:x.p+V::X,rot:x.rot}).collect();
            p.refresh(&mut a,&poses);
        }
        3=>bounce=p.capture(&mut a,&v,&vec![(speed,speed);b.len()],h,c.restitution_threshold),
        4=>p.warm(&mut v),
        5|6=>visits=lanes::solve(&mut p,&mut v,&c,h,op==6),
        7=>p.bounce(&mut a,&mut v,b,c),
        8=>visits=lanes::probe_kernel(&mut p,&mut v,&c,h,false),
        10=>lanes::probe_masks(&p,&a,&mut data),
        11=>{
            let hi=vec![(speed,speed);b.len()];
            p.capture(&mut a,&v,&hi,h,c.restitution_threshold);
            p.warm(&mut v);
            visits=lanes::solve(&mut p,&mut v,&c,h,false);
            p.bounce(&mut a,&mut v,b,c);
            let lo=vec![(0.,0.);b.len()];
            bounce=p.capture(&mut a,&v,&lo,h,c.restitution_threshold);
        }
        13|14=>{
            let hi=vec![(speed,speed);b.len()];
            p.capture(&mut a,&v,&hi,h,c.restitution_threshold);
            if op==13 {
                p.warm(&mut v);
            } else {
                v.fill(BodyVel::default());
                bounce=p.capture(&mut a,&v,&vec![(0.,0.);b.len()],h,c.restitution_threshold);
            }
        }
        _=>unreachable!()
    }
    let mut pushes=Vec::new();
    p.record_pushes(&a,&rows,&mut pushes);
    p.writeback(&a,&mut rows);
    data.extend([prepared as u32,visits as u32,bounce as u32,pushes.len() as u32]);
    data.extend(pushes.iter().map(|x|x.low_subshape as u32));
    for (k,r) in rows.iter().enumerate(){
        lanes::probe_bits(&p,&a,k,&mut data);
        data.extend(r.j.map(f32::to_bits));
        data.extend(r.t.into_iter().flatten().map(f32::to_bits));
        for i in r.ids {xyz(&mut data,v[i].v);xyz(&mut data,v[i].spin);}
    }
    emit(["fill","prepare","refresh","capture","warm","solve","relax","bounce","seed","unused","masks","cycle","unused","retain","recapture"][op as usize],data);
}
pub(super) fn run(){
    let mut m=Mix(7);
    for case in 0..15 {
        let len=if case<12 {2+case%3} else {1};
        let (mut rows, mut rp,mut b)=group(&mut m,len,case);
        for op in [5,6,8] {pass(rows.clone(),&rp,&b,op,10.);}
        if case>=4 && case<12 && case!=5 {continue;}
        for op in [0,1,2,3,4,7] {pass(rows.clone(),&rp,&b,op,10.);}
        for (i,r) in rows.iter_mut().enumerate(){
            r.swept=true;
            r.restitution=0.5;
            r.depth=0.01;
            b[r.ids[1]].v= -r.n*20.;
            for j in 0..r.count{
                let p=&mut rp[i].points[j];
                p.approach= -4.;
                p.responded=j%2==0;
                p.gap=if j==2 {0.5} else {0.};
            }
        }
        for op in [0,3,7] {pass(rows.clone(),&rp,&b,op,10.);}
        pass(rows.clone(),&rp,&b,3,0.);
        let q=b[0].rot.inverse();
        let p=rows[0].anchors[0];
        let mut w=vec![0,9];
        for v in p {xyz(&mut w,v);}
        xyz(&mut w,b[0].p);
        w.extend([q.x,q.y,q.z,q.w].map(f32::to_bits));
        for v in anchors(p,b[0].p,q) {xyz(&mut w,v);}
        emit("anchors",w);
    }
    for case in 0..16 {
        let len=1+case%4;
        let (mut rows,mut rp,mut b)=group(&mut m,len,case);
        for (k,r) in rows.iter_mut().enumerate() {
            r.restitution=0.6;
            r.swept=case%2==0;
            r.rest=0.25;
            r.coeff=None;
            b[r.ids[1]].v= -r.n*12.;
            for (i,p) in rp[k].points.iter_mut().enumerate(){
                p.gap=if i%2==0 {0.} else {0.01};
                p.responded=i%2==0;
                p.approach= -4.;
            }
        }
        for op in [2,5,10,11]{pass(rows.clone(),&rp,&b,op,12.);}
    }
    let c=PhysicsConfig::default();
    for count in 0..=5 {
        let (mut rows,mut pts,b)=group(&mut m,1,3);
        let r=&mut rows[0];
        let rp=&mut pts[0];
        r.count=count;
        if count%2==0 {r.coeff=None;}
        r.ids=[0,1];
        r.swept=count%3==0;
        for (i,pt) in rp.points.iter_mut().enumerate(){
            pt.approach=[-c.restitution_threshold,-c.restitution_threshold.next_up(),f32::INFINITY,f32::NAN][i];
            pt.closing_gap=i%2==1;
            pt.responded=i%2==0;
            pt.gap=if i==2 {-0.}else{pt.gap};
        }
        let mut data=vec![1,12,0,0,c.restitution_threshold.to_bits(),0,0];
        input(&mut data,r,rp,&b,c,0.);
        lanes::check::probe_shadow(r,rp,&b,c.restitution_threshold,&mut data);
        emit("shadow",data);
    }
    for mode in 0..5 {
        let (mut rows,mut rp,b)=group(&mut m,4,5);
        for r in &mut rows {r.swept=false;r.mu=0.5;r.coeff=None;}
        match mode {
            1=>rows[2].mu=0.,
            2=>rows[3].swept=true,
            3=>rp[1].order=[0,1,2,3],
            4=>rows[1].count=3,
            _=>{}
        }
        pass(rows.clone(),&rp,&b,10,10.);
        pass(rows,&rp,&b,5,10.);
    }
    for n in [V::X,V::Y,V::Z,-V::X,V::X*1.01,V::Y*1.01,V::Z*1.01] {
        let (mut rows,mut pts,mut b)=group(&mut m,1,0);
        let r=&mut rows[0];
        r.n=n;
        r.swept=true;
        r.restitution=0.75;
        for body in &mut b {body.v=V::ZERO;body.spin=V::ZERO;}
        b[r.ids[1]].v= -n*0.1;
        let p=&mut pts[0].points[0];
        p.gap=0.;
        p.approach=0.;
        pass(rows.clone(),&pts,&b,3,0.1);
        b[0].v= -n*20.;
        pts[0].points[0].gap=0.001;
        pass(rows.clone(),&pts,&b,13,20.);
        pass(rows.clone(),&pts,&b,14,20.);
        let p=&mut pts[0].points[0];
        p.kn=0.;p.approach= -10.;p.gap=0.;p.responded=true;
        pass(rows.clone(),&pts,&b,7,20.);
        pass(rows,&pts,&b,6,0.);
    }
    for live in 0..2 {
        let (mut rows,mut pts,mut b)=group(&mut m,1,1);
        for body in &mut b {body.v=V::ZERO;body.spin=V::ZERO;}
        let r=&mut rows[0];
        r.swept=false;r.mu=0.;r.j=[1.,2.,0.,0.];
        let rp=&mut pts[0];
        rp.coupling=[0.5,0.];
        rp.points[0].gap= -100.;
        rp.points[1].gap= -100.;
        rp.points[live].kn=1.;
        rp.points[1-live].kn=0.;
        pass(rows,&pts,&b,5,0.);
    }
}
