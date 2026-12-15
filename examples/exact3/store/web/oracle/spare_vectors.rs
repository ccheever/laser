fn words(streams: &[Stream; 4]) -> Vec<u64> {
    streams
        .iter()
        .flat_map(|s| {
            s.staged
                .iter()
                .flat_map(|slot| slot.map_or([0; 3], |(n, id)| [1, n as u64, id]))
        })
        .collect()
}
pub(super) fn cases() {
    use super::{case, example};
    for i in 0..32 {
        let mut native = example();
        let store = &mut native.store;
        let p = native.parts.as_mut().unwrap();
        for j in 0..4 {
            if i & (1 << j) != 0 {
                p.streams[j].staged[0] = Some((10 + j as u32, 70 + j as u64));
                if i % 3 == 0 {
                    p.streams[j].staged[1] = Some((30 + j as u32, 90 + j as u64));
                }
            }
        }
        let failure = match i {
            16..=18 => 4,
            19..=21 => 5,
            _ => 0,
        };
        store.files.get_mut().fail.set(failure);
        let ahead = match i {
            22 => u32::MAX,
            23 => u32::MAX - 2,
            0 | 24 => u32::MAX - 8,
            _ => 200,
        };
        store.ahead = ahead;
        case("staging", i);
        println!("\tvar s: FixedArray[u64,24]=fixed_new()\n\tvar plan: FixedArray[u32,10]=fixed_new()\n\tvar ids: FixedArray[u64,8]=fixed_new()\n\tvar latch: FixedArray[u32,1]=fixed_new()");
        for (k, v) in words(&p.streams).iter().enumerate() {
            if *v != 0 {
                println!("\ts[{k}]={v}");
            }
        }
        p.streams[i % 4].open = Some(77);
        println!(
            "\tvar opened: FixedArray[u64,4]=fixed_new()\n\topened[{}]=77",
            i % 4
        );
        for n in [77, 78] {
            println!(
                "\tif sw_in_use(open: opened.as_slice(), number: {n})!={}: return false",
                p.in_use(n)
            );
        }
        let frozen = i % 2 == 0;
        let due = if p.staging_due(frozen) {
            2
        } else {
            u32::from(p.lacking())
        };
        println!("\tif sw_staging(slots: s.as_slice(), unstaged: false, frozen: {frozen}, runs: false)!={due}: return false");
        let result = p.stage(store);
        let status = match result {
            Ok(()) => 0,
            Err(Refusal::Full) if !p.unstaged => 1,
            Err(Refusal::Full) => 6,
            Err(Refusal::HostFailure(_)) => 7,
            _ => unreachable!(),
        };
        println!("\tlet ok=sw_stage_plan(slots: s.as_slice(), ahead: {ahead}, one: false, edit plan: plan.as_mut_slice())");
        if status == 1 {
            println!("\treturn not ok");
            continue;
        }
        println!("\tif not ok: return false");
        if status == 0 {
            println!(
                "\tif plan[0]!={} or plan[1]!={}: return false",
                store.ahead,
                store.ahead - ahead
            );
            let mut ids = vec![];
            for stream in p.streams {
                for (n, id) in stream.staged.into_iter().flatten() {
                    if n >= ahead {
                        ids.push(id);
                    }
                }
            }
            for (k, id) in ids.iter().enumerate() {
                println!("\tids[{k}]={id}");
            }
        }
        println!("\tlet got=sw_stage_install(edit slots: s.as_mut_slice(), plan: plan.as_slice(), ids: ids.as_slice(), status: {status}, edit latch: latch.as_mut_slice())");
        println!(
            "\tif got!={} or latch[0]!={}: return false",
            if status == 0 {
                store.ahead - ahead
            } else {
                u32::MAX
            },
            u32::from(p.unstaged)
        );
        for (k, v) in words(&p.streams).iter().enumerate() {
            println!("\tif s[{k}]!={v}: return false");
        }
        let stream = i % 4;
        let mut held = p.streams[stream];
        let number = held.staged[usize::from(i % 3 == 0)].map_or(37, |pair| pair.0);
        let result = held.take(number);
        println!("\tvar id: FixedArray[u64,1]=fixed_new()\n\tif sw_spare_take(edit slots: s.as_mut_slice().tail_mut({}).take_mut(6), number: {number}, edit id: id.as_mut_slice())!={}: return false",stream*6,result.is_some());
        p.streams[stream] = held;
        for (k, v) in words(&p.streams)
            .iter()
            .enumerate()
            .skip(stream * 6)
            .take(6)
        {
            println!("\tif s[{k}]!={v}: return false");
        }
        println!("\treturn id[0]=={}", result.unwrap_or(0));
    }
}
pub(super) fn registrations() {
    use super::{case, example};
    for i in 0..16 {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        for j in 0..4 {
            if i & (1 << j) != 0 {
                p.streams[j].staged[0] = Some((10 + j as u32, 99));
            }
        }
        let start = words(&p.streams);
        native.store.ahead = 100;
        p.stage(&mut native.store).unwrap();
        let n = native.store.ahead - 100;
        case("registry", i);
        println!("\tvar s: FixedArray[u64,24]=fixed_new()\n\tvar plan: FixedArray[u32,10]=fixed_new()\n\tvar counts: FixedArray[u64,7]=fixed_new()\n\tvar wanted: FixedArray[u32,16]=fixed_new()\n\tvar file: FixedArray[u64,5]=fixed_new()");
        for (k, v) in start.iter().enumerate() {
            if *v != 0 {
                println!("\ts[{k}]={v}");
            }
        }
        println!("\tif not sw_stage_plan(slots: s.as_slice(), ahead: 100, one: false, edit plan: plan.as_mut_slice()): return false");
        println!("\tif sw_stage_requests(plan: plan.as_slice(), edit wanted: wanted.as_mut_slice())!={n}: return false");
        println!("\tif sw_stage_charges(plan: plan.as_slice(), installed: {n}, edit counts: counts.as_mut_slice())!={}: return false",p.lengths.borrow()[&100]);
        let mut count = 0;
        for (j, stream) in p.streams.iter().enumerate() {
            let mut made = 0;
            for (number, id) in stream.staged.iter().flatten() {
                if *number >= 100 {
                    println!(
                        "\tif wanted[{count}]!={number} or wanted[{}]!={}: return false",
                        count + 1,
                        id % 100
                    );
                    made += 1;
                    count += 2;
                }
            }
            println!("\tif counts[{}]!={made}: return false", 3 + j);
        }
        println!("\tif counts[0]!={n} or counts[1]!=1: return false");
        for (k, v) in words(&p.streams).iter().enumerate() {
            println!("\ts[{k}]={v}");
        }
        for j in 0..4 {
            let number = p.streams[j].spares()[0].unwrap();
            for (slot, n) in p.streams[j].spares().into_iter().enumerate() {
                println!("\tif sw_stage_number(slots: s.as_slice().tail({}).take(6), index: {slot})!={}: return false",j*6,n.map_or(u64::MAX,u64::from));
            }
            p.take_staged(&[(number, 0), (number, 100)], j);
            let f = p.files[&number];
            let args=format!("edit slots: s.as_mut_slice().tail_mut({}).take_mut(6), number: {number}, stream: {j}, edit counts: counts.as_mut_slice(), edit file: file.as_mut_slice()",j*6);
            println!("\tif not sw_stage_first({args}): return false\n\tif sw_stage_first({args}): return false");
            for (slot, n) in p.streams[j].spares().into_iter().enumerate() {
                println!("\tif sw_stage_number(slots: s.as_slice().tail({}).take(6), index: {slot})!={}: return false",j*6,n.map_or(u64::MAX,u64::from));
            }
            println!("\tif file[0]!={} or file[1]!={} or file[2]!={} or file[3]!={} or file[4]!={}: return false",f.number,f.id,f.end,f.referenced,u64::from(f.values));
        }
        println!("\treturn counts[2]=={}", p.files.len());
    }
}

pub(super) fn clean_stream() -> Stream {
    Stream { open: Some(9), staged: [Some((10, 100)), Some((11, 101))] }
}
