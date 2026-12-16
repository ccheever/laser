include!("bindings/order.rs");
use exact_game_core::{Entity, Owner};

fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 0x4907d4fa0126u64;
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let (mut breaks, mut keys) = (0, 0);
    let mut out = [0u32; 64];
    for start in (0..n).step_by(64) {
        let mut expected = Vec::new();
        let mut indices = Vec::new();
        assert!(s.begin(0).unwrap());
        for i in 0..64.min(n - start) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let instance = seed & 4 != 0;
            let scope = match i % 8 {
                0 => u64::MAX,
                1 => seed,
                2 => 1 << 32,
                _ => seed % 5,
            };
            let look = (seed >> 4) % 4;
            let known = seed & 1 == 0;
            let payload = [0, (seed >> 11) as u8, 255, 128, b'\n', 0];
            let mut key = &payload[..if instance {
                (seed as usize >> 20) % 7
            } else {
                0
            }];
            let long;
            if instance && (start + i) % 8191 == 0 {
                long = vec![255; 65537];
                key = &long;
            }
            let (a, b) = ((scope >> 32) as u32, scope as u32);
            let owner = if instance {
                Owner::Instance {
                    scope: (a, b),
                    key: key.into(),
                }
            } else {
                Owner::Entity(Entity {
                    index: a,
                    generation: b,
                })
            };
            expected.push(((owner, look), known, i as u32));
            assert!(
                s.add(0, scope, instance, key, look, known).unwrap(),
                "key {}",
                start + i
            );
            keys += 1;
            indices.push(if i % 2 == 0 {
                seed as u32
            } else {
                seed as u32 % 8
            });
        }
        expected.sort_by_key(|x| (x.0.clone(), x.1));
        expected.dedup_by(|a, b| a.0 == b.0);
        let used = s.finish(0, false, &mut out).unwrap() as usize;
        assert_eq!(
            &out[..used],
            expected.iter().map(|r| r.2).collect::<Vec<_>>(),
            "key batch {start}, {seed}"
        );
        assert!(s.begin(0).unwrap());
        for value in &indices {
            assert!(s.add(0, u64::from(*value), false, &[], 0, false).unwrap());
            breaks += 1;
        }
        indices.sort();
        indices.dedup();
        let used = s.finish(0, true, &mut out).unwrap() as usize;
        assert_eq!(&out[..used], indices, "break batch {start}, {seed}");
    }
    println!("{{\"breaks\":{breaks},\"keys\":{keys}}}");
}
