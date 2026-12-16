use super::*;

pub fn run() {
    sparse();
    let edges=[0.,-0.,f64::NEG_INFINITY,f64::INFINITY,f64::NAN,f64::from_bits(1),1.,1.5,2.];
    let coords=[0.,-0.,f32::NEG_INFINITY,f32::INFINITY,f32::NAN,f32::from_bits(1),0.25];
    let mut cases=0;
    for (i,&x) in coords.iter().enumerate(){
        let y=coords[(i+2)%coords.len()];
        let node=Node{node:1,generation:1,x,y,..Default::default()};
        let mut producer=Producer::new(1,1).unwrap();
        let tables=Tables{roots:vec![1],items:vec![Item{node,children:vec![]}],..Default::default()};
        let mut held=Snapshot::default();
        held.apply(&producer.next(tables).unwrap().unwrap()).unwrap();
        for &scale in &edges {
            let mut reference=PixelGrid::default();
            let mut grid=[0.;6];
            reference.update(&held,true,scale,&[],[]);
            assert_eq!(ffi::scene_update(&mut grid,&[0,1,0,0,0,0],&[0.,0.,x as f64,y as f64],
                true,scale,&[],&[],&mut [0;2],&mut [0;1]).unwrap(),0);
            for j in 0..edges.len(){
                let rect=std::array::from_fn(|k|edges[(j+k)%edges.len()]);
                let mut out=[0.;4];
                assert!(ffi::scene_frame(&grid,1,&rect,&mut out).unwrap());
                let expected=reference.frame(Some(1),rect);
                assert_eq!(out.map(f64::to_bits),expected.map(f64::to_bits),"x={x} y={y} scale={scale} rect={rect:?}");
                cases+=1;
            }
        }
    }
    println!("{cases} grid float edge cases matched");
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
                assert!(a.to_bits()==b.to_bits(),"{a:?} != {b:?} at {step} {id}");
            }
            frames+=1;
        }
    }
    println!("{updates} grid updates and {frames} frames matched");
}

// Permute the input independently of the ordered root list. Keep the
// published origins across removal, insertion, a move and a scale change.
fn sparse() {
    let mut frames = 0;
    let mut updates = 0;
    for n in [1024usize, 4096, 16384] {
        let mut producer = Producer::new(1,1).unwrap();
        let mut snapshot = Snapshot::default();
        let mut reference = PixelGrid::default();
        let capacity = n+1;
        let mut keys = vec![0;capacity];
        let mut grid = vec![0.;3*capacity];
        let mut links = vec![0;3*capacity];
        let mut xy = vec![0.;2*capacity];
        let mut stack = vec![0;capacity];
        let mut changed = vec![0;n];
        let mut seeds = vec![0;n];
        let mut indexing = std::time::Duration::ZERO;
        let id = |j:usize| u32::MAX - (j as u32)*65537;
        for step in 0..4 {
            let mut ids = (0..n).map(id).collect::<Vec<_>>();
            if step>=1 { ids[n/2]=id(n); }
            let coord = |v:u32| [((v&63) as i32-17) as f32/64.,
                                  ((v>>16)&15) as f32/16. + step as f32/64.];
            let mut tables = Tables { roots:ids.clone(), ..Default::default() };
            ids.rotate_left(n/3+step);
            if step%2==1 { ids.reverse(); }
            let mut coords = Vec::new();
            for &v in &ids {
                let [x,y]=coord(v);
                let node=Node {node:v,generation:1,x,y,..Default::default()};
                tables.items.push(Item {node,children:vec![]});
                coords.extend([x as f64,y as f64]);
            }
            let mut forest = vec![n as u32];
            forest.extend(&tables.roots);
            forest.resize(2*n+1,0);
            let revision = producer.next(tables).unwrap().unwrap();
            snapshot.apply(&revision).unwrap();
            producer.acknowledge(&Acknowledgement{session:1,generation:1,
                revision:revision.header.revision}).unwrap();
            let removed=if step==1 {vec![id(n/2)]} else {vec![]};
            let scale=if step==3 {2.} else {1.5};
            let expected=reference.update(&snapshot,step==0,scale,&ids,removed.iter().copied());
            let start=Instant::now();
            let count=ffi::scene_sparse_update(&mut keys,&mut grid,&ids,&forest,&coords,
                step==0,scale,&ids,&removed,&mut links,&mut xy,&mut seeds,&mut stack,&mut changed).unwrap();
            indexing+=start.elapsed();
            assert_eq!(count as usize,expected.len(),"n={n} step={step}");
            assert_eq!(&changed[..expected.len()],expected,"n={n} step={step}");
            updates+=1;
            for &v in ids.iter().chain([0,1,id(n/2)].iter()) {
                let rect=[0.375,-0.5,19.625,4.125];
                let expected=reference.frame(Some(v),rect);
                let mut got=[0.;4];
                assert!(ffi::scene_sparse_frame(&keys,&grid,true,v,&rect,&mut got).unwrap());
                assert_eq!(got.map(f64::to_bits),expected.map(f64::to_bits),"n={n} step={step} ID={v}");
                frames+=1;
            }
        }
        println!("{n} sparse IDs, four K updates in {indexing:?}");
    }
    println!("{updates} sparse grid updates and {frames} frames matched");
}
