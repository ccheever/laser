use crate::{ffi, hex, list};
use std::collections::BTreeMap;
pub fn run(n: usize, emit: bool) {
    let mut seed = 931371u64;
    for i in 0..n {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let nonce = if i % 2 == 0 {
            u64::MAX - i as u64
        } else {
            seed
        };
        let step = i as u32 % 5;
        let (paths, result) = if step == 4 {
            ("quad.wgpu\0wgpu.frame".to_owned(), 0)
        } else {
            let (label, output) = if step == 0 {
                ("quad".to_owned(), nonce)
            } else {
                let p = step - 1;
                (format!("cold{p}"), nonce.wrapping_add(p as u64 * 24))
            };
            (
                format!("{label}\0{label}.exm\0{label}.vulkan\0{label}.wgpu"),
                output,
            )
        };
        if emit {
            println!("reading {step} {nonce} {result} {}", hex(paths.as_bytes()));
        } else {
            let mut dst = [127; 48];
            assert_eq!(
                ffi::gb_reading(step, nonce, &mut dst).unwrap(),
                result,
                "{step} {nonce}"
            );
            assert_eq!(&dst[..paths.len()], paths.as_bytes(), "{step}");
            assert!(dst[paths.len()..].iter().all(|&p| p == 0));
        }
        let sources = (0..4u8).map(|a| {
            let mut bytes = [a; 32];
            if !emit {
                bytes.fill(0);
                bytes[(i / 6) % 32] = a;
            }
            bytes
        }).collect::<Vec<_>>();
        let mut events = Vec::new();
        let mut keys = Vec::new();
        let mut calls = Vec::new();
        let mut handles = BTreeMap::new();
        let mut entries = BTreeMap::new();
        for j in 0..(i % 6) {
            let id = ((seed >> (j * 3)) % 2) as u32;
            let generation = (j / 3) as u32;
            let key = sources[((seed >> (j * 2 + 18)) % 4) as usize];
            events.extend([0, id, generation]);
            keys.extend(key);
            handles.insert((id, generation), key);
            let h = if j > 0 && i % 3 == 0 {
                *handles.keys().next().unwrap()
            } else {
                (id, generation)
            };
            let key = handles[&h];
            let src = sources.iter().position(|s| *s == key).unwrap() as u32;
            entries.insert(key, (calls.len() / 2) as u32);
            calls.extend([(events.len() / 3) as u32, src]);
            events.extend([1, h.0, h.1]);
            keys.extend([0; 32]);
        }
        let order = entries.into_values().collect::<Vec<_>>();
        if emit {
            println!(
                "fixture {} {} {} {} {}",
                list(&events),
                hex(&keys),
                hex(sources.as_flattened()),
                list(&calls),
                list(&order)
            );
        } else {
            let mut jobs = [0; 24];
            let mut ids = [0; 12];
            let result =
                ffi::gb_fixture(&events, &keys, sources.as_flattened(), &mut jobs, &mut ids)
                    .unwrap();
            assert_eq!(
                result,
                ((order.len() as u64) << 32) | (calls.len() as u64 / 2),
                "{events:?} {keys:?}"
            );
            assert_eq!(&jobs[..calls.len()], calls, "{events:?} {keys:?}");
            assert_eq!(&ids[..order.len()], order, "{events:?} {keys:?}");
        }
    }
    if !emit {
        println!("reading_paths {n}\nfixture_jobs {n}");
    }
}
