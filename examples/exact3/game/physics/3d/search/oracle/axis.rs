fn axis(i:usize){
    let [a,z]=[0,1].map(|j|{
        let mut m=Body::default();
        m.pose=Pose::IDENTITY;
        m.pose.translation=V::new(if i%7==0{1048576.}else{1.},j as f32,-1.);
        m.rot=m.pose.rotation;
        if (i+j)%4==0{m.mass.local_centre=[0.25,0.5,0.125];}
        m.p=m.pose.translation+m.centre_offset();
        m.rigid.ccd_mode=((i+j)%2) as _;
        if i%3==0{m.target=Some(Pose::IDENTITY);}
        m
    });
    let b=&[a,z];
    let ids=[0,1];
    let flight=&[0,1].map(|j|Flight{at:j as f32*0.0625,clamped:i%11==j,..Default::default()});
    let (va,vz)=(V::X*[0.,-1.,0.125,2.,3.][i%5],V::Y*0.25);
    let (ra,rz)=(0.5,1.25);
    let rates=[V::X*if i%5==0{1.5}else{0.},V::Z*if i%7==1{2.}else{0.}];
    let turning=rates[0].length()*ra+rates[1].length()*rz;
    let prescribed=i%4==1;
    let prescribed_roots=prescribed || i%7==1;
    let contact=i%6==2;
    let budget=(i%2) as u32;
    let slop=0.03125;
    let allowance=if i%3==1{0.0078125}else{slop};
    let inscribed=slop;
    let (clock,time,remain)=(0.125,if i<320{0.0625}else{0.},0.5);
    let config=PhysicsConfig{dt:1.,..Default::default()};
    let left=remain-time;
    let n=[V::X,V::Y,-V::X,V::new(0.6,0.8,0.)][(i/5)%4];
    let region=(i/4)%2==0;
    let share=if i%9==1{0.5}else{1.};
    let sigma=[-0.25,-0.01,-0.001,0.,0.0001,0.0625,0.25,0.5,2.,16.][(i/7)%10];
    let eps=0.00001;
    let plane=|_:V|sigma-0.0001;
    let snap=|_:V|if i%9==0{0.125}else{0.};
    let closing=|n:V,_:bool|(-(vz-va).dot(n)+rates[0].length()*ra)+rates[1].length()*rz;
    let error=|n|snap(n)+paths::drift_error(&a,va,rates[0].length(),ra,n,config.dt)
        +paths::drift_error(&z,vz,rates[1].length(),rz,n,config.dt);
    // GRANT
    let mut w=vec![4,prescribed as _,prescribed_roots as _,contact as _,budget,region as _];
    w.extend([slop,allowance,inscribed,turning,clock,time,remain,config.dt,sigma,plane(n),snap(n),eps,share,closing(n,region)].map(f32::to_bits));
    v(&mut w,n);
    for j in 0..2{
        let m=b[j];
        for x in [m.origin(),m.p,vec3(m.mass.local_centre),m.centre_offset(),[va,vz][j],rates[j]]{v(&mut w,x);}
        w.extend([[ra,rz][j].to_bits(),flight[j].at.to_bits(),m.rigid.ccd_mode as _,m.target.is_some() as _,flight[j].clamped as _]);
    }
    let dt=grant(n,sigma,eps,share,region);
    w.extend([reserve(n,inscribed).to_bits(),dt.is_some() as _,dt.unwrap_or_default().to_bits()]);
    emit("grant",w)
}
