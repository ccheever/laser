fn victim_vectors() {
    use super::{case, example, Run, RunFile};
    for i in 0..97usize {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        let files = native.store.files.get_mut();
        p.seal = [16384, 65536, 131072, 1 << 20][(i / 8) % 4];
        let count = if i < 8 || i == 96 { 2 } else { i % 5 + 1 };
        for j in 0..count {
            let number = 8 + j as u32;
            let (used, referenced) = match i {
                0 => (8192, 0),
                1 => (8191, 0),
                2 => (8192 + j as u64, 0),
                3 => (8191 - j as u64, 0),
                96 => [(10000, 3000), (7500, 0)][j],
                4 => (4096 + j as u64, 0),
                5 => (65536, 16384),
                6 => (8192, 8192),
                7 => (8192, 6144),
                _ => {
                    let bytes = ((i * 34129 + j * 10301) % 130000) as u64 + 1;
                    (bytes, bytes / 5 * ((i + j) % 5) as u64)
                }
            };
            p.files.insert(
                number,
                RunFile {
                    number,
                    values: true,
                    end: used + UNIT,
                    referenced,
                    ..Default::default()
                },
            );
            if i % 2 == 1 || i == 4 || i == 96 {
                p.allocations.borrow_mut().insert(number, 64 << 20);
            }
        }
        let mut parts = Vec::new();
        if i >= 8 && i != 96 {
            for j in 0..(i % 4 + 1) {
                let key = vec![j as u8];
                let named = (1 << 8) | (1 << 10) | (1 << 12);
                let part = Part {
                    first: key.clone(),
                    last: key,
                    file: 5,
                    offset: 4096 + j as u64 * 4096,
                    length: ((i * 13 + j * 541) % 4096 + 88) as u32,
                    named,
                    ..Default::default()
                };
                p.save_summary(
                    &part,
                    vec![
                        (8, 2000 + j as u32 * 10000),
                        (10, 3100),
                        (8, 5555),
                        (12, 32768),
                        (72, 4096),
                    ],
                );
                parts.push(part);
            }
            p.list.push(Run {
                held: Some(Rc::new(parts.clone())).into(),
                root: super::Ref {
                    file: 5,
                    offset: 65536,
                    checksum: 2,
                },
                sums: Default::default(),
                adjacent: 0.into(),
            });
        }
        let file = [8, 10, 12, 72][i % 4];
        let (cost, slices) = p.planned(file);
        let stop = p.stop();
        case("mvplan", i);
        println!("\tvar work: FixedArray[u64,4]=fixed_new()\n\twork[2]=1");
        for part in &parts {
            let named = part.named;
            let length = part.length;
            println!("\tif not sw_victim_names(named: {named}, file: {file}): return false");
            println!("\tif sw_victim_names(named: {named}, file: 9): return false");
            for &(n, bytes) in p.summary(part).unwrap().iter() {
                println!("\tif not sw_victim_pointer(edit work: work.as_mut_slice(), stop: {stop}, length: {length}, file: {file}, named: {n}, bytes: {bytes}, finish: false, estimate: false): return false");
            }
            println!("\tif not sw_victim_pointer(edit work: work.as_mut_slice(), stop: {stop}, length: {length}, file: {file}, named: 0, bytes: 0, finish: true, estimate: false): return false");
        }
        println!("\treturn work[0]=={cost} and work[2]=={slices}");
        let candidates = p.candidates().copied().collect::<Vec<_>>();
        let before = p.relocation_bytes();
        let chosen = p.choose(files).unwrap();
        case("mvchoice", i);
        println!("\tvar s: FixedArray[u64,12]=fixed_new()");
        for f in &candidates {
            let (plan, slices) = p.planned(f.number);
            println!("\tif sw_victim_offer(edit state: s.as_mut_slice(), file: {}, used: {}, live: {}, seal: {}, plan: {plan}, slices: {slices}, fullest: false)!={}: return false",f.number,p.used(f),f.referenced,p.seal,u32::from(p.marked.contains(&f.number)));
        }
        let selected = match chosen {
            Choice::File(r) => Some(r),
            Choice::None => None,
            Choice::Confirming => panic!("all summaries present"),
        };
        let action = selected.map_or(0, |r| if r.forced { 2 } else { 1 });
        println!("\tif sw_victim_choose(state: s.as_slice(), binds: {}, disabled: false)!={action}: return false",p.binds());
        if let Some(r) = selected {
            let at = if r.forced { 6 } else { 0 };
            for (j, x) in [u64::from(r.file), r.plan, r.bound, r.used]
                .into_iter()
                .enumerate()
            {
                println!("\tif s[{}]!={x}: return false", at + j + 2);
            }
        }
        println!("\treturn true");
        case("mvcharge", i);
        println!("\tvar largest: u64=0");
        for (j, f) in candidates.iter().enumerate() {
            println!("\tlet cost{j}=sw_victim_charge(live: {}, used: {}, plan: 0, rewritten: 0, active: false)\n\tif largest<cost{j}: largest=cost{j}",f.referenced,p.used(f));
        }
        println!("\tif largest!={before}: return false");
        if let Some(mut r) = selected {
            r.rewritten = [0, r.plan / 2, r.plan + 1][i % 3];
            p.relocating = Some(r);
            println!("\tif sw_victim_charge(live: {}, used: 0, plan: {}, rewritten: {}, active: true)!={}: return false",p.files[&r.file].referenced,r.plan,r.rewritten,p.relocation_bytes());
            for n in [r.file + 1, r.file] {
                Relocating::retire(&mut p.relocating, n);
                println!(
                    "\tif sw_victim_retire(active: {}, retired: {n})!={}: return false",
                    r.file,
                    p.relocating.is_none()
                );
            }
        }
        println!("\treturn true");
    }
}
