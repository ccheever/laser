fn directory_vectors() {
    use exact_store_api::{OpenDecision, Refusal};
    opening_inventory();
    let mut i = 0;
    for prior in 0..3 {
        for choice in 0..4 {
            for short in [false, true] {
                if short && (prior != 1 || choice == 3) {
                    continue;
                }
                let files = Fixture::new();
                let d = crate::WebDirectory::new(files.clone());
                let path = Path::new("");
                if prior != 0 {
                    drop(d.open(path, 6).unwrap());
                }
                if prior == 2 {
                    let r = d.destroy_checked(path).unwrap();
                    for n in r.finished {
                        files.bytes.borrow_mut().remove(&n);
                    }
                    for n in r.needed {
                        files.bytes.borrow_mut().insert(n, vec![]);
                    }
                }
                let prev = d.read_manifests(path).unwrap().0;
                let (slot, generation, recorded, live) = prev.map_or((1, 0, 0, 2), |(slot, m)| {
                    (slot, m.generation, m.epoch, m.log.unwrap_or(m.next - 1))
                });
                files.ops.borrow_mut().clear();
                if short {
                    files.fail.set(2);
                }
                let result = match choice {
                    0 => d.open(path, recorded).map(|s| (s, recorded)),
                    1 => d.open(path, 9).map(|s| (s, 9)),
                    2 => d.open_next(path),
                    _ => d
                        .open_next_when(path, &mut |_| OpenDecision::Commit(rows(0, 1)))
                        .map(|x| x.unwrap()),
                };
                let (status, end, epoch, stopped) = match result {
                    Ok((s, epoch)) => (0, s.state.generation, epoch, s.stopped.is_some()),
                    Err(Refusal::Full) => (6, 0, 0, false),
                    Err(other) => panic!("{other:?}"),
                };
                let target = if choice == 0 {
                    recorded
                } else if choice == 1 {
                    9
                } else {
                    0
                };
                case("directoryopen", i);
                i += 1;
                println!("\treturn sw_test_open(prior: {prior}, batch: {}, next_writer: {}, requested: {target}, generation: {generation}, recorded: {recorded}, slot: {slot}, live: {live}, short: {short}, trace: {}, status: {status}, end: {end}, epoch: {epoch}, stopped: {stopped})",choice==3,choice>=2,literal(&files.ops.borrow()));
            }
        }
    }
    for (i, present) in [
        vec![],
        vec![0],
        vec![1],
        vec![1, 0],
        vec![0, 1, 2],
        vec![0, 1, 7, 5, 3],
        vec![0, 1, u32::MAX],
    ]
    .into_iter()
    .enumerate()
    {
        let files = Fixture::default();
        for n in &present {
            files.bytes.borrow_mut().insert(*n, vec![]);
        }
        let d = crate::WebDirectory::new(files.clone());
        files.calls.borrow_mut().clear();
        let decision = d.destroy_checked(Path::new(""));
        let ok = decision.is_ok();
        if !ok {
            assert!(matches!(decision, Err(Refusal::Busy)))
        }
        case("directoryempty", i);
        println!("\tvar p: FixedArray[u32,8]=fixed_new()\n\tvar c: FixedArray[u32,2]=fixed_new()");
        for (j, id) in files.present().into_iter().enumerate() {
            println!("\tp[{j}]={id}");
        }
        println!("\tlet listed=p.as_slice().take({})", present.len());
        println!("\tif sw_has_slots(present: listed)!={ok}: return false");
        if ok {
            for id in files.calls.borrow().iter().filter(|&&id| id > 1) {
                println!("\tif sw_empty_files(edit cursor: c.as_mut_slice(), present: listed, length: 0)!=1 or c[1]!={id}: return false");
            }
            println!("\tif sw_empty_files(edit cursor: c.as_mut_slice(), present: listed, length: 0)!=0: return false");
        }
        println!("\treturn true");
    }
    for (i, previous) in [0, 1, 2, 3].into_iter().enumerate() {
        let files = Fixture::new();
        let d = crate::WebDirectory::new(files.clone());
        let path = Path::new("");
        if previous > 0 {
            drop(d.open(path, 1).unwrap());
        }
        if previous > 1 {
            d.destroy_checked(path).unwrap();
        }
        if previous == 3 {
            files.bytes.borrow_mut().insert(11, vec![]);
        }
        let state = d.read_manifests(path).unwrap().0.map(|(_, m)| m);
        files.ops.borrow_mut().clear();
        let r = d.destroy_checked(path).unwrap();
        case("directorydestroy", i);
        println!("\tvar p: FixedArray[u32,8]=fixed_new()\n\tvar named: FixedArray[u32,1]=fixed_new()\n\tnamed[0]=2");
        for (j, id) in files.present().into_iter().enumerate() {
            println!("\tp[{j}]={id}");
        }
        println!("\treturn sw_test_destroy(p: p.as_slice().take({}), named: named.as_slice(), exists: {}, destroyed: {}, next: {}, need: {}, publish: {})",files.present().len(),state.is_some(),state.is_some_and(|m|m.destroyed()),state.map_or(0,|m|m.next),r.needed[0],!files.ops.borrow().is_empty());
    }
}

fn opening_inventory() {
    for (i, mask) in [0, u32::MAX, 0xaaaa_aaaa, 4, 8, 1 << 20, 0xff00]
        .into_iter()
        .enumerate()
    {
        let files = Fixture::new();
        let d = crate::WebDirectory::new(files.clone());
        let path = Path::new("");
        drop(d.open(path, 6).unwrap());
        for n in [3, 5, 7, 9, 10, 11, 12, 16, 20, 22] {
            files.bytes.borrow_mut().insert(n, vec![]);
        }
        let present = files.present();
        files.queries.borrow_mut().clear();
        files.kept.set(mask);
        let opened = d.open(path, 7).unwrap();
        case("retireopen", i);
        println!("\tvar c: FixedArray[u32,4]=fixed_new()\n\tvar p: FixedArray[u32,16]=fixed_new()\n\tvar m: FixedArray[u64,28]=fixed_new()\n\tvar f: FixedArray[u32,16]=fixed_new()");
        for (j, id) in present.iter().enumerate() {
            println!("\tp[{j}]={id}");
        }
        println!("\tlet listed=p.as_slice().take({})", present.len());
        let mut reply = false;
        let mut needed = false;
        for id in files.queries.borrow().iter() {
            let size = if needed { 16 } else { 0 };
            let args=format!("edit c: c.as_mut_slice(), present: listed, manifest: m.as_slice(), live: {}, native: true, kept: {reply}, edit finished: f.as_mut_slice().take_mut({size})",opened.live());
            println!("\tif sw_open_inventory({args})!=1 or c[2]!={id}: return false");
            reply = mask & (1 << id) != 0;
            if !reply && !needed {
                println!("\tif sw_open_inventory(edit c: c.as_mut_slice(), present: listed, manifest: m.as_slice(), live: {}, native: true, kept: false, edit finished: f.as_mut_slice().take_mut(0))!=2: return false",opened.live());
                needed = true;
            }
        }
        println!("\tif sw_open_inventory(edit c: c.as_mut_slice(), present: listed, manifest: m.as_slice(), live: {}, native: true, kept: {reply}, edit finished: f.as_mut_slice())!=0: return false",opened.live());
        for (k, v) in opened.requests.finished.iter().enumerate() {
            println!("\tif f[{k}]!={v}: return false");
        }
        println!("\treturn c[3]=={}", opened.requests.finished.len());
    }
}
