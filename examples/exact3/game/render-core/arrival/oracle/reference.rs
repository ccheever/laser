#![allow(dead_code, unused_variables)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for n in v {
        print!(" {}", n)
    }
    println!()
}
include!(concat!(env!("OUT_DIR"), "/queue_oracle.rs"));
fn main() {
    queue::traces();
    for i in 0u32..128 {
        let tag = i & 1;
        let saved = (tag ^ ((i >> 1) & 1), (i >> 2) & 1, (i >> 3) & 1);
        let key = match (i >> 4) & 3 {
            0 => "ab",
            1 => "ac",
            2 => "a",
            _ => "",
        };
        let hit = (tag, 0, 0) == saved && (tag == 0 || key == "ab");
        row("snapshot", vec![i, hit as u32]);
    }
    let mut seed = 0x1e33a7u32;
    for n in 0..=24 {
        let mut scopes = exact_game_core::data::KeyMap::new();
        let mut v = vec![n];
        for i in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let scope = match i {
                0 => Some(u32::MAX),
                1 => None,
                2 => Some(0),
                _ => Some(seed % 18),
            };
            scopes.set(scope, i);
            v.extend([scope.unwrap_or_default(), scope.is_some() as u32]);
        }
        v.push(scopes.len() as u32);
        v.extend(scopes.values().copied());
        row("scopes", v);
    }
    let a: Rc<dyn Any> = Rc::new(1);
    let b: Rc<dyn Any> = Rc::new(1);
    for i in 0..128u32 {
        let bit = |n: u32| i & (1 << n) != 0;
        let owner = bit(0).then_some((i >> 1) & 1);
        let shelf = bit(2).then_some(if bit(3) { &a } else { &b });
        let w = Waiting {
            owner: 0,
            shelf: a.clone(),
            ready: Box::new(|| false),
        };
        row("matches", vec![i, overlaps(&w, owner, shelf) as u32]);
        let mut state = State {
            counters: Counters {
                bytes_uploaded: 8,
                payloads_written: 12,
            },
            gpu: Gpu { external: false },
            epoch: 2,
        };
        if bit(1) {
            state.publish(i as u64, bit(0))
        } else {
            state.epoch += 1
        }
        row(
            "publish",
            vec![
                i,
                state.counters.bytes_uploaded as u32,
                state.counters.payloads_written as u32,
                state.gpu.external as u32,
                state.epoch as u32,
            ],
        );
        let r = Renderer {
            last_picture_writer: bit(2).then_some(i % 5),
            own: bit(0),
            retain: bit(1),
        };
        let mut waits = vec![];
        let mut v = vec![i];
        for j in 0..8 {
            let owner = (i + 5 * j) % 7;
            let ready = bit(j % 7);
            v.extend([owner, ready as u32]);
            waits.push(Waiting {
                owner,
                shelf: a.clone(),
                ready: Box::new(move || ready),
            });
        }
        let called = drain(&r, &mut waits);
        v.extend([waits.len() as u32, called.len() as u32]);
        v.extend(waits.iter().map(|w| w.owner));
        v.extend(called);
        row("drain", v);
    }
    for stride in [0, 1, 4, 8, 16, 32] {
        for vertices in [0, 1, 4, 0x3fffffff, 0x40000000, u32::MAX] {
            for indices in [0, 1, 0x3fffffff, 0x40000000] {
                let size = capacity(stride as u64, vertices, indices);
                row(
                    "capacity",
                    vec![stride, vertices, indices, size as u32, (size >> 32) as u32],
                );
            }
        }
    }
}
