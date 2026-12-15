fn drive_with_batch(
    factory: &impl StoreDirectory,
    dir: &Path,
    seed: u64,
    steps: usize,
    scripted: bool,
    build: impl Fn(Vec<Operation>) -> Result<Batch, Refusal>,
) -> Result<(), Difference> {
    let reference = reference::Directory::default();
    let mut check = Check { seed, step: 0 };
    let mut progress = [0; 4];
    let mut action = sc_k::sc_drive(&mut progress, steps as u64, scripted, 0, 0).unwrap();
    let mut expected = check.accept("reference open", reference.open(dir, progress[1]))?;
    let mut found = check.accept("open", factory.open(dir, progress[1]))?;
    let mut generator = Generator::new(seed);
    while action == 1 {
        check.step = progress[0] as usize;
        let mut visited = 0;
        let tag = match generator.next(check.step) {
            Step::Commit(ops, durability) => {
                let have = check.accept("batch", build(ops.clone()))?;
                check.accept("reference commit", expected.submit(&ops))?;
                check.accept("commit", found.commit(&have, durability))?;
                1
            }
            Step::Get(key) => {
                check.answers("get", expected.get(key), found.get(key))?;
                2
            }
            Step::Many(keys) => {
                check.answers("get_many", expected.get_many(&keys), found.get_many(&keys))?;
                3
            }
            Step::Range(range, limit) => {
                let want = range_read(&expected, range, limit);
                visited = want.as_ref().map_or(0, |v| v.len() as u32);
                check.answers("range with reads", want, range_read(&found, range, limit))?;
                4
            }
            Step::Space => {
                check.space(&expected)?;
                check.space(&found)?;
                5
            }
            Step::Maintain => {
                check.maintain(&mut expected)?;
                check.maintain(&mut found)?;
                6
            }
            Step::Takeover(ops) => {
                let requested = progress[1];
                let recorded = requested + 1;
                let refusal = Refusal::Superseded {
                    requested,
                    recorded,
                };
                let mut actual = None;
                let mut model = None;
                let mut stale = None;
                let mut ops = Some(ops);
                for i in 0.. {
                    match sc_k::sc_handover(progress[3], i).unwrap() {
                        0 => break,
                        1 => {
                            actual = Some(check.accept("new writer", factory.open(dir, recorded))?)
                        }
                        2 => {
                            model =
                                Some(check.accept(
                                    "reference new writer",
                                    reference.open(dir, recorded),
                                )?)
                        }
                        3 => stale = Some(check.accept("stale batch", build(ops.take().unwrap()))?),
                        4 => check.equal(
                            "reference stale commit",
                            Err(refusal.clone()),
                            expected.commit(stale.as_ref().unwrap(), Durability::Strict),
                        )?,
                        n @ (5 | 6) => check.equal(
                            if n == 5 {
                                "superseded commit"
                            } else {
                                "repeated superseded commit"
                            },
                            Err(refusal.clone()),
                            found.commit(stale.as_ref().unwrap(), Durability::Strict),
                        )?,
                        n @ (7 | 8) => {
                            let stale = stale.as_ref().unwrap();
                            let keys: Vec<_> = stale.entries().map(|(key, _)| key).collect();
                            let model = model.as_mut().unwrap();
                            let actual = actual.as_mut().unwrap();
                            if n == 7 {
                                check.answers(
                                    "after refused commit",
                                    model.get_many(&keys),
                                    actual.get_many(&keys),
                                )?;
                            } else {
                                check.stale_reads(&found, actual, model, &keys, stale)?;
                            }
                        }
                        9 => check.accept(
                            "close stale writer",
                            factory.close(std::mem::replace(&mut found, actual.take().unwrap())),
                        )?,
                        10 => check.accept(
                            "close reference writer",
                            reference
                                .close(std::mem::replace(&mut expected, model.take().unwrap())),
                        )?,
                        _ => unreachable!(),
                    }
                }
                7
            }
        };
        action = sc_k::sc_drive(&mut progress, steps as u64, scripted, tag, visited).unwrap();
    }
    match action {
        2 => {
            return check.equal(
                "accepted writer takeovers",
                steps / 64,
                progress[3] as usize,
            )
        }
        3 => return check.equal("accepted visitor reads", true, false),
        4 => (),
        5 => return check.accept("close", factory.close(found)),
        _ => unreachable!(),
    }
    let epoch = progress[1];
    let mut step = [0];
    let mut live = Some(found);
    let mut model = Some(expected);
    for index in 0.. {
        let op = sc_k::sc_script(&mut step, steps as u64, index).unwrap();
        check.step = step[0] as usize;
        let invalid = Refusal::KeyOutOfBounds { bytes: 0 };
        match op {
            0 => return Ok(()),
            1..=4 => {
                let (request, why) = match op {
                    1 => (Operation::Delete(vec![]), invalid),
                    2 => (
                        Operation::Delete(vec![0; MAX_KEY_BYTES + 1]),
                        Refusal::KeyOutOfBounds {
                            bytes: MAX_KEY_BYTES + 1,
                        },
                    ),
                    3 => (
                        Operation::Delete(RESERVED_PREFIX.to_vec()),
                        Refusal::ReservedKey,
                    ),
                    _ => (
                        Operation::Put(vec![0], vec![0; MAX_BATCH_BYTES - 6]),
                        Refusal::BatchOutOfBounds,
                    ),
                };
                check.equal("invalid batch", Err(why), build(vec![request]))?;
            }
            5 => check.equal("invalid get", Err(invalid), live.as_ref().unwrap().get(&[]))?,
            6 => check.equal(
                "invalid get_many",
                Err(invalid),
                live.as_ref().unwrap().get_many(&[&[0], &[]]),
            )?,
            7 => check.equal(
                "invalid range",
                Err(invalid),
                rows(
                    live.as_ref().unwrap(),
                    Range {
                        hi: Bound::Excluded(&[]),
                        ..ALL
                    },
                    usize::MAX,
                ),
            )?,
            8 => {
                check.answers(
                    "before close",
                    rows(model.as_ref().unwrap(), ALL, usize::MAX),
                    rows(live.as_ref().unwrap(), ALL, usize::MAX),
                )?;
                check.accept("close", factory.close(live.take().unwrap()))?;
                check.accept("reference close", reference.close(model.take().unwrap()))?;
                let found = check.accept("reopen", factory.open(dir, epoch))?;
                let expected = check.accept("reference reopen", reference.open(dir, epoch))?;
                let entries =
                    check.accept("reference after reopen", rows(&expected, ALL, usize::MAX))?;
                check.equal(
                    "after reopen",
                    &entries,
                    &check.accept("range after reopen", rows(&found, ALL, usize::MAX))?,
                )?;
                let mut probes: Vec<_> = entries.iter().rev().map(|(k, _)| k.as_slice()).collect();
                probes.push(&[11]);
                for key in &probes {
                    check.answers("get after reopen", expected.get(key), found.get(key))?;
                }
                check.answers(
                    "get_many after reopen",
                    expected.get_many(&probes),
                    found.get_many(&probes),
                )?;
                check.space(&expected)?;
                check.space(&found)?;
                live = Some(found);
                model = Some(expected);
            }
            9 => {
                let current = check.accept("open maximal epoch", factory.open(dir, Epoch::MAX))?;
                let requested = epoch - 1;
                check.equal(
                    "lower epoch open",
                    Some(Refusal::Superseded {
                        requested,
                        recorded: Epoch::MAX,
                    }),
                    factory.open(dir, requested).err(),
                )?;
                check.accept("close previous writer", factory.close(live.take().unwrap()))?;
                check.accept("close current writer", factory.close(current))?;
            }
            10 => {
                check.accept("destroy", factory.destroy(dir))?;
                let empty = check.accept("open after destroy", factory.open(dir, 0))?;
                let entries = check.accept("read after destroy", rows(&empty, ALL, usize::MAX))?;
                check.equal("destroy empties store", Vec::new(), entries)?;
                check.equal("get after destroy", Ok(None), empty.get(&[0]))?;
                check.space(&empty)?;
                check.accept("close after destroy", factory.close(empty))?;
            }
            _ => unreachable!(),
        }
    }
    unreachable!()
}
