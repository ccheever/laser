#[allow(clippy::too_many_arguments)]
fn batch_pass(groups:&[Group],packs:&mut [lanes::Pack],rows:&mut [Row],
              b:&mut [Body],vels:&mut [BodyVel],c:PhysicsConfig,h:f32,relax:bool,
              skip:usize,steps:u32,warm:bool)->u64 {
    let mut input=pass_rows(rows,&[]);
    for p in packs.iter(){
        input.extend((0..lanes::L).map(|i|p.pass_row(i)));
    }
    let bodies=vels.iter().zip(b.iter()).map(|(v,b)| k::P2PassBody{
        vx:v.v.x,vy:v.v.y,spin:v.spin,mass:b.mass.inv_mass,inertia:b.mass.inv_inertia
    }).collect::<Vec<_>>();
    let order=groups.iter().map(|g|k::P2Batch{count:g.len.into(),lanes:g.lanes.into(),
        pack:g.pack,row:g.rows[0].try_into().unwrap()}).collect::<Vec<_>>();
    let mut impulses=vec![0;input.len()*7];
    let mut motion=vec![0;vels.len()*7];
    let result=k::p2_batch(&input,&bodies,&order,rows.len().try_into().unwrap(),&k::settings(c,h,relax),
        skip.try_into().unwrap(),steps,warm,&mut impulses,&mut motion).unwrap();
    assert_eq!(result.status,0);
    let (singles,packed)=impulses.split_at(rows.len()*7);
    store_pass(rows,&mut [],singles);
    for (p,slots) in packs.iter_mut().zip(packed.chunks_exact(lanes::L*7)){
        for (i,v) in slots.chunks_exact(7).enumerate(){p.store_lane(i,v);}
    }
    let f=f32::from_bits;
    for ((b,v),x) in b.iter_mut().zip(vels).zip(motion.chunks_exact(7)){
        v.v=V::new(f(x[0]),f(x[1]));
        v.spin=f(x[2]);
        if x[3]!=0 {
            b.v=V::new(f(x[4]),f(x[5]));
            b.spin=f(x[6]);
        }
    }
    result.amount
}
