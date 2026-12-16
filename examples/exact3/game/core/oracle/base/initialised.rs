#![allow(dead_code, unused_imports)]
include!("initialised_games.rs");

fn sample(sim:&Sim) {
    let save=Sim::inspect(&sim.save()).unwrap();
    let [(id,digest)]=save.content.as_slice() else {panic!()};
    let blob=&sim.world().resource::<Blob>().0;
    println!("{id}\n{digest}\n{}\n{}",blob.len(),blob[0]);
}

fn main() {
    eprintln!("{}\n{}",Blob::ID,data::CONTENT_BYTES);
    for n in [2u32,33,255,2048] {
        let (source,a,b)=source(n as usize);
        eprintln!("{n}\n{a}\n{b}");
        let mut game=Sim::new_with::<Supplied>((),7,Identity::default(),&source,&[(Blob::ID,a),(Blob::ID,b)]).unwrap();
        for (tick,digest) in [(0,a),(1,b),(3,b),(3,a),(5,b)] {
            eprintln!("{tick}\n{digest}");
            edit(&mut game,Blob::ID,digest,tick).unwrap();
        }
        let mut loaded=Sim::load_with::<Supplied>(&game.save(),&source).unwrap();
        sample(&loaded);
        for _ in 0..6 {loaded.step(1);sample(&loaded);}
        sample(&Sim::new::<Computed>(n,7,Identity::default()).unwrap());
    }
}
