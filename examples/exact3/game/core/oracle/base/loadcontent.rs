#![allow(dead_code, unused_imports)]
include!("loadcontent_games.rs");

fn bytes(save:&[u8]) {
    eprintln!("{}",save.len());
    for block in save.chunks(8) {
        let mut word=[0u8;8];
        word[..block.len()].copy_from_slice(block);
        eprintln!("{}",u64::from_le_bytes(word));
    }
}
fn sample(sim:&Sim) {
    let saved = Sim::inspect(&sim.save()).unwrap();
    let [(id, digest)] = saved.content.as_slice() else { panic!() };
    let bytes = &sim.world().resource::<Blob>().0;
    let check = bytes.iter().fold(0u64, |h,b| h.wrapping_mul(257).wrapping_add(u64::from(*b)));
    println!("{id}\n{digest}\n{}\n{check}",bytes.len());
}
fn main() {
    eprintln!("{}",Blob::ID);
    for n in [1u32, 8, 127, 1024] {
        eprintln!("{n}");
        let (source, a, b)=source(n as usize);
        let mut game=start::<0>(&source,a);
        for (tick,digest) in [(3,a),(0,b),(2,a),(2,b),(4,b)] {
            eprintln!("{tick}\n{digest}");
            edit(&mut game,Blob::ID,digest,tick).unwrap();
        }
        let save=game.save();
        bytes(&save);
        let only_a=Content::default();
        assert_eq!(only_a.add(encode(&Blob(vec![17; n as usize]))),a);
        let Err(LoadError::Content(f))=Sim::load_with::<Supplied>(&save,&only_a) else { panic!() };
        println!("{}",f.data.code.strip_prefix('E').unwrap().parse::<u32>().unwrap());
        let mut loaded=Sim::load_with::<Supplied>(&save,&source).unwrap();
        sample(&loaded);
        for _ in 0..5 { loaded.step(1); sample(&loaded); }

        let mut game=Sim::new::<Computed>(n,7,Identity::default()).unwrap();
        game.set_args(8192u32);
        game.step(1);
        let save=game.save();
        bytes(&save);
        sample(&Sim::load::<Computed>(&save).unwrap());
    }
}
