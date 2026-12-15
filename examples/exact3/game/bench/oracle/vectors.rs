use exact_game_bench as reference;
fn main() {
    let mut x = 0xc0de_u32;
    let mut bytes = Vec::new();
    for i in [0, 1, 63, 64, 511, 512, 24999, 199999, u32::MAX].into_iter()
        .chain((0..128).map(|_| {x=x.wrapping_mul(1664525).wrapping_add(1013904223); x})) {
        bytes.extend(i.to_le_bytes());
        bytes.extend(reference::scramble(i).to_le_bytes());
    }
    emit("mix", &bytes, 137);
    laws(); workloads(); forests(); refusals();
}
fn emit(tag:&str, bytes:&[u8], n:usize) {
    print!("{tag} {n} ");
    for b in bytes {print!("{b:02x}");}
    println!();
}
fn laws(){
    use reference::{copies::*,joins::Shape,hier::Grove};
    let mut data=vec![];
    let mut count=0;
    for (i,c) in cells().iter().enumerate(){
        for v in [u32::try_from(i).expect("value exceeds the target format"),c.moving.entities,c.moving.percent,c.moving.clustered as u32,u32::try_from(c.rows).expect("value exceeds the target format"),c.cadence as u32] {
            data.extend(v.to_le_bytes());
        }
    }
    emit("cells",&data,cells().len());
    data.clear();
    for mut c in cells().into_iter().take(30) {
        for n in [0,1,63,64,65,511,512,513,1025] {
            c.moving.entities=n;
            for v in [n,c.moving.percent,c.moving.clustered as u32,u32::try_from(c.rows).expect("value exceeds the target format"),c.cadence as u32] {
                data.extend(v.to_le_bytes());
            }
            let law=c.law();
            for v in [law.pages,law.copied,law.hashed] { data.extend(v.to_le_bytes()); }
            count+=1;
        }
    }
    emit("copies",&data,count);
    data.clear();
    for entities in [0,1,63,64,65,513,1025] {
        for rows in [512,64] {
            for one_in in [0,1,4,20,100] {
                let law=Shape{entities,one_in}.law(rows);
                for v in [entities,rows,one_in] {data.extend(v.to_le_bytes());}
                for v in [law.matched,law.words,law.pages] {data.extend(v.to_le_bytes());}
            }
        }
    }
    emit("joins",&data,data.len()/36);
    data.clear();
    for entities in [0,99,100,64000,u32::MAX] {
        for trees in [false,true] {
            for leaves in [false,true] {
                data.extend(entities.to_le_bytes());
                data.extend([u8::try_from(trees).expect("value exceeds the target format"),u8::try_from(leaves).expect("value exceeds the target format")]);
                data.extend(Grove{entities,trees,leaves}.law().to_le_bytes());
            }
        }
    }
    emit("hier",&data,data.len()/14);
    data.clear();
    let shape=Shape{entities:129,one_in:4};
    let (mut a,mut b,mut c)=(vec![],vec![],vec![]);
    for i in (0..shape.entities).filter(|i|shape.matches(*i)){
        let (x,y,z)=shape.rows(i);
        a.push(x);b.push(y);c.push(z);
    }
    data.extend(reference::joins::read_packed(&a,&b,&c).to_le_bytes());
    reference::joins::write_packed(&a,&b,&mut c);
    for i in 0..a.len(){ for x in [a[i].x,b[i].y,c[i].z]{data.extend(x.to_le_bytes());} }
    emit("packed",&data,a.len());
}

include!(env!("VERDICT"));
fn workloads(){
    use reference::{copies::*,joins::*};
    let mut data=vec![];
    for entities in [1,63,64,65,127,129]{
        for rows in [64,512]{
            for (percent,clustered) in [(1,true),(10,false),(25,true),(100,true)]{
                let moving=Moving{entities,percent,clustered};
                let cell=Cell{moving,rows,cadence:Cadence::EveryTick};
                let mut j=Journaled::new(cell);
                let count=j.tick();
                for v in [entities,u32::try_from(rows).expect("value exceeds the target format"),percent,clustered as u32]{data.extend(v.to_le_bytes());}
                data.extend(count.to_le_bytes());
            }
        }
    }
    emit("journal",&data,data.len()/24);
    data.clear();
    for entities in [1,64,65,513]{
        for rows in [64,512]{
            for one_in in [1,4,20,100]{
                let s=Shape{entities,one_in};
                let mut sim=world(s,rows);
                let before=read(&sim.world());
                assert_eq!(before.to_bits(),read_each(&sim.world()).to_bits());
                sim.edit(|w|write(w));
                let after=read(&sim.world());
                let law=s.law(u32::try_from(rows).expect("value exceeds the target format"));
                for v in [entities,u32::try_from(rows).expect("value exceeds the target format"),one_in,before.to_bits(),after.to_bits()]{data.extend(v.to_le_bytes());}
                for v in [law.matched,law.words,law.pages]{data.extend(v.to_le_bytes());}
            }
        }
    }
    emit("query",&data,data.len()/44);
    data.clear();
    for n in [0,1,3,7,13]{
        let mut called=0u32;
        let best=reference::least(n,||called+=1);
        for v in [n,called,best.is_infinite() as u32]{data.extend(v.to_le_bytes());}
    }
    emit("timer",&data,data.len()/12);
    data.clear();
    for bar in [1.5,2.5,0.,f64::INFINITY]{
        for reading in [0.,1.5,2.5,3.,f64::INFINITY,f64::NAN]{
            let met=verdict(reading,bar).ends_with("(met)");
            data.extend(reading.to_le_bytes());data.extend(bar.to_le_bytes());data.push(met as u8);
        }
    }
    emit("verdict",&data,data.len()/17);
}

fn forests() {
    use exact_game_bench::hier::{Forest,Grove,Movers};
    use exact_game_core::{Identity,Sim,Transform};
    let mut data=Vec::new();
    let mut count=0;
    for entities in [0,9,10,19,20,100,111] {
        for trees in [false,true] {
            for leaves in [false,true] {
                let grove=Grove{entities,trees,leaves};
                let mut sim=Sim::new::<Forest>(grove,1,Identity::default()).unwrap();
                sim.step(3);
                let w=sim.world();
                let keys:Vec<_>=w.query::<&Transform>().iter().map(|(e,_)|e).collect();
                data.extend(entities.to_le_bytes());
                data.extend([u8::try_from(trees).expect("value exceeds the target format"),u8::try_from(leaves).expect("value exceeds the target format")]);
                data.extend((u32::try_from(keys.len()).expect("length exceeds the target format")).to_le_bytes());
                for (entity,t) in w.query::<&Transform>().iter() {
                    let parent=w.parent(entity).map(|e| u32::try_from(keys.iter().position(|k| *k==e).unwrap()).expect("value exceeds the target format")).unwrap_or(u32::MAX);
                    data.extend(parent.to_le_bytes());
                    data.push(w.resource::<Movers>().list.contains(&entity) as u8);
                    for x in [t.0.translation.x,t.0.translation.y,t.0.rotation.z,t.0.rotation.w] {
                        data.extend(x.to_le_bytes());
                    }
                }
                count+=1;
            }
        }
    }
    emit("forests",&data,count);
}

fn refusals() {
    use reference::{copies::cells,joins::*};
    use std::panic::{catch_unwind,AssertUnwindSafe};
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    let mut data=vec![];
    let mut cell=cells()[0];
    cell.rows=0;
    data.push(catch_unwind(||cell.law()).is_err() as u8);
    for entities in [0,1] {
        data.push(catch_unwind(|| Shape{entities,one_in:1}.law(0)).is_err() as u8);
    }
    let shape=Shape{entities:3,one_in:1};
    let (a,b,c)=shape.rows(2);
    for na in 0..=3usize {
        for nb in 0..=3usize {
            for nc in 0..=3usize {
                let a=vec![a;na]; let b=vec![b;nb]; let mut c=vec![c;nc];
                let read=catch_unwind(||read_packed(&a,&b,&c));
                let write=catch_unwind(AssertUnwindSafe(||write_packed(&a,&b,&mut c)));
                data.extend([u8::try_from(na).expect("value exceeds the target format"),u8::try_from(nb).expect("value exceeds the target format"),u8::try_from(nc).expect("value exceeds the target format"),read.is_err() as u8,write.is_err() as u8]);
                data.extend(read.unwrap_or_default().to_le_bytes());
                for row in c {data.extend(row.z.to_le_bytes());}
            }
        }
    }
    std::panic::set_hook(hook);
    emit("refusals",&data,67);
}
