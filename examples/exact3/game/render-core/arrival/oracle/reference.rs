#![allow(dead_code, unused_variables)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for n in v {
        print!(" {}", n)
    }
    println!()
}
fn main() {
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
