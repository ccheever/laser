use crate::{ffi, hex, list};
use exact_gpu_device::Stages;
use std::collections::BTreeSet;

struct Entry {
    stage: Stages,
}
struct Reflection {
    entries: Vec<Entry>,
}
struct Module {
    entry_points: Vec<()>,
}
struct Input {
    reflection: Reflection,
    module: Module,
}
include!(concat!(env!("S"), "/target_checks.rs"));

pub fn run(n: usize, emit: bool) {
    let mut state = 193582377u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    for i in 0..n {
        let mut data = Vec::new();
        let ok = i % 7 != 0;
        if i % 6 != 1 {
            data.extend(DXC_VERSION.as_bytes())
        }
        if i % 6 == 2 {
            data.pop();
        }
        if i % 6 == 3 {
            data.push(0xff);
        }
        if i % 6 != 4 {
            data.extend(DXIL_VERSION.as_bytes())
        }
        if i % 6 == 5 {
            data.pop();
        }
        if !emit {
            if i % 11 == 0 {
                data.truncate(next() as usize % (data.len() + 1));
            }
            if i % 5 == 0 && !data.is_empty() {
                let pos = next() as usize % data.len();
                data[pos] = (i / 5) as u8;
            }
            for _ in 0..next() % 15 {
                data.push((next() >> 16) as u8);
            }
        }
        let group = [0, 1, 252, 253, 254, 255, 256, u32::MAX, next()][i % 9];
        let (a, b) = (dxc(ok, &data), space(group));
        if emit {
            println!("dxc {ok} {} {a} {group} {b}", hex(&data));
        } else {
            assert_eq!(ffi::gb_dxc_open(ok, &data).unwrap(), a, "{ok} {data:?}");
            assert_eq!(ffi::gb_dxc_space(group).unwrap(), b, "{group}");
        }
        let mode = i as u32 % 3;
        let len = if emit {
            (i / 3) % 4
        } else {
            (next() >> 16) as usize % 9
        };
        let count = if i % 4 == 0 { len + 1 } else { len };
        let entries = (0..len)
            .map(|j| Entry {
                stage: match (i / 3 + j) % 3 {
                    0 => Stages::Vertex,
                    1 => Stages::Compute,
                    _ => Stages::Fragment,
                },
            })
            .collect();
        let shader = Input {
            reflection: Reflection { entries },
            module: Module {
                entry_points: vec![(); count],
            },
        };
        let stages = shader
            .reflection
            .entries
            .iter()
            .map(|e| e.stage as u8)
            .collect::<Vec<_>>();
        let want = target(mode, &shader);
        if emit {
            println!("target {mode} {count} {} {want}", hex(&stages));
        } else {
            assert_eq!(
                ffi::gb_target(mode, count as u32, &stages).unwrap(),
                want,
                "{mode} {count} {stages:?}"
            );
        }
        let width = if i % 2 == 0 { 32 } else { 64 };
        let unique = i % 4 < 2;
        let mut keys = Vec::new();
        for j in 0..len {
            let mut k = vec![0; width];
            let pos = if i % 2 == 0 { 0 } else { width - 1 };
            k[pos] = if emit {
                [2, 1, 2, 0][j]
            } else {
                ((next() >> 16) % 4) as u8
            };
            keys.push(k);
        }
        let order = if unique {
            keys.iter()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|k| keys.iter().position(|v| v == k).unwrap() as u32)
                .collect::<Vec<_>>()
        } else {
            let mut ids = (0..len as u32).collect::<Vec<_>>();
            ids.sort_by_key(|&i| &keys[i as usize]);
            ids
        };
        let flat = keys.concat();
        if emit {
            println!("keyorder {width} {unique} {} {}", hex(&flat), list(&order));
        } else {
            let mut out = vec![0; len];
            let used = ffi::gb_key_order(&flat, width as u32, unique, &mut out).unwrap();
            assert_eq!(used as usize, order.len(), "{keys:?}");
            assert_eq!(&out[..used as usize], order, "{keys:?} {unique}");
        }
    }
    if !emit {
        println!("dxc_version {n}\ndxc_space {n}\ntarget_entries {n}\ndigest_order {n}");
    }
}
