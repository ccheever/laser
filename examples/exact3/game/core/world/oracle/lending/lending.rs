use std::io::Write;

fn capture(w: &mut World, op: u32, f: impl FnOnce(&mut World)) {
    let path = format!("lending/{}.bin", std::thread::current().name().unwrap());
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    let mut word = |n: u32| file.write_all(&n.to_le_bytes()).unwrap();
    let before: Vec<_> = w.query::<&Value>().iter().map(|(e, v)| (e, v.0)).collect();
    word(op);
    word(before.len() as u32);
    for &(e, v) in &before {
        word(e.index); word(e.generation); word(v as u32);
    }
    f(w);
    let after: Vec<_> = w.query::<&Value>().iter().map(|(e, v)| (e, v.0)).collect();
    assert_eq!(before.len(), after.len());
    for ((a,_), (b,v)) in before.iter().zip(after) {
        assert_eq!(*a, b);
        word(v as u32);
    }
}

#[test]
fn seeded() {
    let mut rng = 101u32;
    for trial in 0..36 {
        let mut sim = Sim::new::<Example>((), trial, Identity::default()).unwrap();
        sim.edit(|w| {
            let ids: Vec<_> = w.query::<&Value>().iter().map(|(e,_)|e).collect();
            for e in ids { w.despawn(e); }
            for _ in 0..(2 + trial % 8) {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                if rng & 0x80 != 0 { w.spawn(()); }
                w.spawn((Value((rng % 5000) as i32 - 2500),));
            }
            let op = (trial % 3) as u32;
            capture(w, op, |w| {
                let targets: Vec<_> = w.query::<&Value>().iter().map(|(e,_)| e).collect();
                let first = targets[0];
                let last = *targets.last().unwrap();
                w.for_each_with::<Value>(|e, mut value, others| {
                    match op {
                        0 if e == first => value.0 = 10,
                        0 => value.0 += others.get(first).unwrap().0,
                        1 => {
                            let d = others.iter().map(|(_, v)| (v.0 - value.0).abs()).min().unwrap();
                            value.0 += d;
                        }
                        _ if e != last => {
                            let held = &mut value.0;
                            *held = 10;
                            *held += read_world(&others, last);
                        }
                        _ => (),
                    }
                });
            });
        });
    }
}
