pub(super) fn steps() {
    use super::{case, example};
    use crate::space::literal;
    let mut i = 0;
    for step in [Step::Append, Step::Sync, Step::Root] {
        for writes in [0, 2, 524288, 524289] {
            if writes != 0 && step != Step::Append {
                continue;
            }
            for synced in [vec![], vec![9], vec![9, 8, 7]] {
                for fault in [0, 1, 2, 8, 9] {
                    let mut n = example();
                    let p = n.parts.as_mut().unwrap();
                    let s = &mut n.store;
                    let f = s.files.get_mut().clone();
                    f.bytes.borrow_mut().insert(9, vec![0; 64]);
                    f.fail.set(fault);
                    f.trace.borrow_mut().clear();
                    let publication = Publication {
                        synced: synced.clone(),
                        late: vec![],
                        dead: vec![],
                        layout: Layout::default(),
                        job: Job {
                            frozen: false,
                            from: 0,
                            to: 0,
                        },
                    };
                    p.holder = Some(Holder {
                        state: p.state(),
                        building: None,
                        publication: Some(publication),
                        step,
                        kind: 2,
                        written: BTreeMap::new(),
                        calls: 3,
                    });
                    if writes > 0 {
                        hold(&p.writes, 9, 64, &vec![1; writes], true);
                    }
                    let before = s.written.1;
                    let slot = s.slot;
                    let ok = p.step(s).is_ok();
                    let after = p.holder.as_ref().map_or(3, |h| h.step as u32);
                    let calls = p.holder.as_ref().map_or(0, |h| h.calls);
                    case("holdstep", i);
                    i += 1;
                    println!("\treturn sw_test_holder_step(step: {}, size: {writes}, sync: {}, fault: {fault}, slot: {slot}, trace: {}, ok: {ok}, after: {after}, calls: {calls}, bytes: {})",step as u32,literal(&synced.iter().map(|n|*n as u8).collect::<Vec<_>>()),literal(&f.trace.borrow()),s.written.1-before);
                }
            }
        }
    }
    let mut i = 0;
    for dirty in [vec![], vec![5, 7]] {
        for late in [vec![], vec![9, 12]] {
            for dead in [vec![], vec![10, 11]] {
                for frozen in [false, true] {
                    for fault in [0, 1, 2, 8] {
                        let mut n = example();
                        let p = n.parts.as_mut().unwrap();
                        let s = &mut n.store;
                        let f = s.files.get_mut().clone();
                        if frozen {
                            f.bytes.borrow_mut().insert(s.ahead, vec![]);
                            assert!(super::write::freeze(s).unwrap());
                        }
                        f.fail.set(fault);
                        f.trace.borrow_mut().clear();
                        p.unsynced.extend(dirty.iter().copied());
                        p.unstaged = true;
                        s.requests.finished.clear();
                        let before = s.written.1;
                        let slot = s.slot;
                        let publication = Publication {
                            synced: vec![],
                            late: late.clone(),
                            dead: dead.clone(),
                            layout: Layout::default(),
                            job: Job {
                                frozen,
                                from: 0,
                                to: 0,
                            },
                        };
                        let ok = p.root(s, publication).is_ok();
                        case("holdroot", i);
                        i += 1;
                        let bytes =
                            |a: &[u32]| literal(&a.iter().map(|n| *n as u8).collect::<Vec<_>>());
                        println!("\treturn sw_test_holder_root(dirty: {}, late: {}, dead: {}, frozen: {frozen}, fault: {fault}, slot: {slot}, trace: {}, ok: {ok}, after: {}, written: {}, staged: {}, left: {}, finished: {})",bytes(&dirty),bytes(&late),bytes(&dead),literal(&f.trace.borrow()),s.slot,s.written.1-before,p.unstaged,p.unsynced.len(),bytes(&s.requests.finished));
                    }
                }
            }
        }
    }
    let mut i = 0;
    for staged in [false, true] {
        for which in 0..4 {
            let mut n = example();
            let p = n.parts.as_mut().unwrap();
            let s = &mut n.store;
            let file = if staged {
                p.stage(s).unwrap();
                p.streams[which].spares()[0].unwrap()
            } else {
                p.streams[which].open = Some(99);
                99
            };
            let spares = p.streams.map(|s| s.spares());
            let stream = p.streams.map(|s| s.open);
            p.holder = Some(Holder {
                state: p.state(),
                building: None,
                publication: None,
                step: Step::Append,
                kind: 2,
                written: BTreeMap::from([(file, 20)]),
                calls: 3,
            });
            let unnamed = p.discard();
            case("holdfailure", i);
            i += 1;
            println!("\tvar spare: FixedArray[u64,8]=fixed_new()\n\tvar opened: FixedArray[u64,4]=fixed_new()");
            for (j, id) in spares.as_flattened().iter().enumerate() {
                println!("\tspare[{j}]={}", id.map_or(u64::MAX, u64::from));
            }
            for (j, id) in stream.iter().enumerate() {
                println!("\topened[{j}]={}", id.map_or(u64::MAX, u64::from));
            }
            println!("\tif sw_holder_discard(staged: spare.as_slice(), edit streams: opened.as_mut_slice(), file: {file}, keep: false)!={}: return false",if !unnamed.is_empty(){1}else if p.unsynced.contains(&file){2}else{0});
            for (j, stream) in p.streams.iter().enumerate() {
                println!(
                    "\tif opened[{j}]!={}: return false",
                    stream.open.map_or(u64::MAX, u64::from)
                );
            }
            println!("\treturn true");
        }
    }
    for (i, size) in [0, 1, 524287, 524288, 524289].into_iter().enumerate() {
        let mut n = example();
        let p = n.parts.as_mut().unwrap();
        if size != 0 {
            hold(&p.writes, 9, 64, &vec![1; size], true);
        }
        case("holderjob", i);
        println!("\tif sw_holder_paused(queued: {size}, slice_bytes: {SLICE}, stalled: false, whole: false)!={}: return false",p.paused());
        p.read_stalled.set(true);
        println!("\treturn sw_holder_paused(queued: {size}, slice_bytes: {SLICE}, stalled: true, whole: false)=={}",p.paused());
    }
}
