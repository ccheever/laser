use super::*;

pub fn run() {
    let mut random_state = 747;
    let mut producer = Producer::new(1,1).unwrap();
    let mut snapshot = Snapshot::default();
    let mut reference = PixelGrid::default();
    let mut grid = [0.; 99];
    let mut links = [0; 99];
    let mut xy = [0.; 66];
    let mut stack = [0; 33];
    let mut changed = [0; 32];
    let mut tables = Tables { roots: vec![1],..Default::default() };
    for id in 1..=32 {
        let p = id/2;
        let node=Node {node:id as u32, generation:1, ..Default::default()};
        tables.items.push(Item {node, children: (2*id..=2*id+1).filter(|c| *c<=32).map(|c|c as u32).collect()});
        links[3*id]=p as u32;
        links[3*id+2]=links[p*3+1];
        links[p*3+1]=id as u32;
    }
    let mut scale = 3.;
    let (mut updates,mut frames)=(0,0);
    for step in 0..400 {
        updates+=1;
        let whole=step%61==0;
        if step%19==0 {
            scale=[2.,3.,1.5,0.,f64::NAN,f64::INFINITY,2.25][(step/19)%7];
        }
        let dirty=[random(&mut random_state)%32+1,random(&mut random_state)%32+1,1];
        for &id in &dirty {
            let item=&mut tables.items[id as usize-1];
            let coord=|s: &mut u32| ((random(s)%10000) as i32-5000) as f32/64.;
            item.node.x=coord(&mut random_state);
            item.node.y=coord(&mut random_state);
            xy[id as usize*2]=item.node.x as f64;
            xy[id as usize*2+1]=item.node.y as f64;
        }
        let r=producer.next(tables.clone()).unwrap().unwrap();
        snapshot.apply(&r).unwrap();
        producer.acknowledge(&Acknowledgement{session:1,generation:1,revision:r.header.revision}).unwrap();
        let delta=reference.update(&snapshot,whole,scale,&dirty,[]);
        let n=ffi::scene_update(&mut grid,&links,&xy,whole,scale,&dirty,&[],&mut stack,&mut changed).unwrap();
        assert_eq!(delta,&changed[..n as usize],"step {step}");
        for id in 0..=32 {
            let rect=[random(&mut random_state) as i32 as f64/1048576.,-0.5,30.375,44.];
            let expected=reference.frame(Some(id),rect);
            let mut got=[0.;4];
            assert!(ffi::scene_frame(&grid,id,&rect,&mut got).unwrap());
            for (a,b) in got.into_iter().zip(expected){
                assert!(a.to_bits()==b.to_bits() || a.is_nan() && b.is_nan(),"{a:?} != {b:?} at {step} {id}");
            }
            frames+=1;
        }
    }
    println!("{updates} grid updates and {frames} frames matched");
}
