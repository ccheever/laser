
// Appended after the untouched Held game and the original replayed helper.
fn main() {
    assert!(Counters::COUNTED);
    for seed in [false,true] {
        for n in [1_000u32,8_000,64_000] {
            let mut sim=Sim::new::<Held>((),1,Identity::default()).unwrap();
            if seed {sim.inject_present(PresentFault::SpareAtNextEdit);}
            let mut spawned=Vec::new();
            let mut extra=None;
            let print=|op:u32,(work,r):(u64,PresentReport)| {
                println!("{n} {seed} {op} {work} {} {}",r.added,r.removed);
            };
            print(0,replayed(&mut sim,|w|{
                spawned=(0..n).map(|i|w.spawn(Id(i))).collect();
                w.resource_mut::<Instances>().0=n;
            }));
            print(1,replayed(&mut sim,|_|{}));
            print(2,replayed(&mut sim,|w|extra=Some(w.spawn(Id(n)))));
            if seed {break;}
            print(3,replayed(&mut sim,|w|{w.despawn(extra.take().unwrap());}));
            print(4,replayed(&mut sim,|w|{
                for &e in &spawned[(n/8) as usize..] {w.despawn(e);}
                w.resource_mut::<Instances>().0=n/8;
            }));
            print(5,replayed(&mut sim,|w|{w.spawn(Id(n));}));
        }
    }
    // Replay the ignored timing case's inputs. Compare work, not wall time.
    for n in [1_000u32,8_000,64_000] {
        let mut sim=Sim::new::<Held>((),1,Identity::default()).unwrap();
        sim.edit(|w| {
            for i in 0..n {w.spawn(Id(i));}
            w.resource_mut::<Instances>().0=n;
        });
        let print=|op:u32,(work,r):(u64,PresentReport)| {
            println!("{n} measure {op} {work} {} {}",r.added,r.removed);
        };
        for op in 0..3 {print(op,replayed(&mut sim,|_|{}));}
        for i in 0..9 {
            let mut e=None;
            print(3+2*i,replayed(&mut sim,|w|e=Some(w.spawn(Id(n)))));
            print(4+2*i,replayed(&mut sim,|w|{w.despawn(e.unwrap());}));
        }
    }
}
