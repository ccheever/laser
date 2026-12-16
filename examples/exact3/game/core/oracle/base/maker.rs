#![allow(dead_code, unused_imports)]
include!("maker_games.rs");

fn sample(sim: &Sim) {
    let saved = Sim::inspect(&sim.save()).unwrap();
    let [(id, digest)] = saved.content.as_slice() else { panic!() };
    let bytes = &sim.world().resource::<Blob>().0;
    let check = bytes.iter().fold(0u64, |h,b| h.wrapping_mul(257).wrapping_add(u64::from(*b)));
    for word in [*id, *digest, bytes.len() as u64, u64::from(bytes[0]), check] {
        println!("{word}");
    }
}
fn code(fragment: Fragment) -> u32 {
    fragment.data.code.strip_prefix('E').unwrap().parse().unwrap()
}
fn main() {
    eprintln!("{}",Blob::ID);
    for n in [1u32, 8, 127, 1024] {
        eprintln!("{n}");
        let mut sim = Sim::new::<Computed>(n, 7, Identity::default()).unwrap();
        sample(&sim);
        sim.set_args(8192u32);
        sim.step(1);
        let loaded = Sim::load::<Computed>(&sim.save()).unwrap();
        sample(&loaded);
        let (source, digest, _) = source(n as usize + 1);
        eprintln!("{digest}");
        let supplied = start::<0>(&source,digest);
        sample(&supplied);
        if n == 1024 {
            let before = sim.save();
            let Err(Refused::Content(fragment)) = edit(&mut sim, Blob::ID, 0, 1) else { panic!() };
            assert_eq!(before,sim.save());
            println!("{}",code(fragment));
        }
    }
    let Err(SimError::InitialContent(fragment)) = Sim::new::<WrongArgs>((),0,Identity::default()) else { panic!() };
    println!("{}",code(fragment));
}
