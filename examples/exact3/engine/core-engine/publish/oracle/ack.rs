// Compile the production receipt method unchanged on its four live fields.
extern crate self as exact_scene;
struct Acknowledgement {
    session: u64,
    generation: u32,
    revision: u64,
}
struct Publisher {
    session: u64,
    generation: u32,
    acknowledged: u64,
    flight: Option<u64>,
}
include!(concat!(env!("TMPDIR"),"/method.rs"));

fn main() {
    // Host::new and the eight acknowledged deltas in publisher::tests.
    for n in 1..=9 {
        observe(n-1,n,1,1,n);
    }
    for base in [0,1,u64::MAX-1] {
        for flight in [0,base+1] {
            for revision in [0,base,base+1,99] {
                for (s,g) in [(1,1),(2,1),(1,2)] {
                    observe(base,flight,s,g,revision);
                }
            }
        }
    }
    let mut seed = 101u64;
    for i in 0..24 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        observe(seed-1,seed,1,1,seed-i%3);
    }
}

fn observe(base:u64, flight:u64, session:u64, generation:u32, revision:u64) {
    let mut p = Publisher { session:1, generation:1, acknowledged:base,
        flight:(flight!=0).then_some(flight) };
    let result = p.acknowledge(&Acknowledgement { session, generation, revision });
    let code = match result {
        Ok(())=>0,
        Err(e) if e.starts_with("an acknowledgement from another session")=>1,
        Err(e) if e.starts_with("revision ")=>2,
        Err(e)=>panic!("{e}"),
    };
    println!("{base} {flight} {session} {generation} {revision} {code} {} {}",p.acknowledged,p.flight.unwrap_or_default());
}
