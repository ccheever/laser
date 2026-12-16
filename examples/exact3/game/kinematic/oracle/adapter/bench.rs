        for i in 0.. {
            let op=k::kin_bench_setup(i).unwrap();
            let pose=Pose{translation:vec3(op.origin),..Pose::IDENTITY};
            match op.action {
                1=>{w.spawn((Transform(pose),Collider::new(Shape::Box{half:vec3(op.vector)})));}
                2=>{w.spawn((Transform(pose),Character::new(op.size,op.height)));break;}
                _=>unreachable!()
            }
        }
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
use laser_k as k;
fn vec3(v:k::GMV3)->Vec3 {Vec3::new(v.x,v.y,v.z)}
fn main(){
    let mut sim=Sim::new::<Tiles>((),1,Identity::default()).unwrap();
    sim.step(1);
    let e=sim.edit(|w|w.query::<&Character>().iter().map(|r|r.0).next().unwrap());
    let mut operations=[0u32;3];
    let mut samples=[0;30];
    let mut r=k::kin_run(Default::default(),0.0,&mut samples).unwrap();
    loop {
        match r.action {
            1=>sim.edit(|w|{
                let _=collide::of(w);
                let began=Instant::now();
                r=k::kin_run(r,0.0,&mut samples).unwrap();
                while r.action==2 {
                    let q=k::kin_bench_query(r.op,r.index).unwrap();
                    operations[r.op as usize]+=1;
                    let origin=vec3(q.origin);
                    let motion=vec3(q.vector);
                    match q.action {
                        3=>{std::hint::black_box(collide::of(w).raycast(&Ray{origin,direction:motion,max:q.size,filter:Filter::ALL}));}
                        4=>{std::hint::black_box(collide::of(w).sweep(&Cast{shape:Shape::Sphere{radius:q.size},pose:Pose{translation:origin,..Pose::IDENTITY},motion,filter:Filter::ALL}));}
                        5=>{std::hint::black_box(walk(w,e,motion));}
                        _=>unreachable!()
                    }
                    r=k::kin_run(r,0.0,&mut samples).unwrap();
                }
                r=k::kin_run(r,began.elapsed().as_secs_f64(),&mut samples).unwrap();
            }),
            4=>{
                let mut text=[0;400];
                let n=k::kin_timing(r.op,k::kin_median(&samples).unwrap(),&mut text).unwrap();
                std::io::Write::write_all(&mut std::io::stdout(),&text[..n as usize]).unwrap();
                r=k::kin_run(r,0.0,&mut samples).unwrap();
            }
            5=>break,
            _=>unreachable!()
        }
    }
    eprintln!("K_QUERIES {} {} {}",operations[0],operations[1],operations[2]);
}
