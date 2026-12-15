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
    let mut model = None;
    let mut live = None;
    for op in Requests::new(0) {
        match op {
            1 => model = Some(check.accept("reference open", reference.open(dir, progress[1]))?),
            2 => live = Some(check.accept("open", factory.open(dir, progress[1]))?),
            _ => unreachable!(),
        }
    }
    let mut expected = model.unwrap();
    let mut found = live.unwrap();
    let mut generator = Generator::new(seed);
    while action == 1 {
        check.step = progress[0] as usize;
        let mut visited = 0;
        let tag = match generator.next(check.step) {
            Step::Commit(ops, durability) => {
                let mut packet = None;
                let mut batch = None;
                for op in Requests::new(1) {
                    match op {
                        32 => {
                            packet = Some(check.accept("reference batch", expected.prepare(&ops))?)
                        }
                        3 => batch = Some(check.accept("batch", build(ops.clone()))?),
                        4 => check
                            .accept("reference commit", expected.send(packet.as_ref().unwrap()))?,
                        5 => check
                            .accept("commit", found.commit(batch.as_ref().unwrap(), durability))?,
                        _ => unreachable!(),
                    }
                }
                1
            }
            Step::Get(key) => {
                check.pair(2, "get", || expected.get(key), || found.get(key))?;
                2
            }
            Step::Many(keys) => {
                check.pair(
                    3,
                    "get_many",
                    || expected.get_many(&keys),
                    || found.get_many(&keys),
                )?;
                3
            }
            Step::Range(range, limit) => {
                check.pair(
                    4,
                    "range with reads",
                    || {
                        let v = range_read(&expected, range, limit);
                        visited = v.as_ref().map_or(0, |v| v.len() as u64);
                        v
                    },
                    || range_read(&found, range, limit),
                )?;
                4
            }
            Step::Space => {
                for op in Requests::new(5) {
                    match op {
                        12 => check.space(&expected)?,
                        13 => check.space(&found)?,
                        _ => unreachable!(),
                    }
                }
                5
            }
            Step::Maintain => {
                for op in Requests::new(6) {
                    match op {
                        14 => check.maintain(&mut expected)?,
                        15 => check.maintain(&mut found)?,
                        _ => unreachable!(),
                    }
                }
                6
            }
            Step::Takeover(ops) => {
                let requested = progress[1];
                let recorded = sc_k::sc_target(requested, 1).unwrap();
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
    check.equal(
        "accepted writer takeovers",
        sc_k::sc_takeovers(steps as u64).unwrap() as usize,
        progress[3] as usize,
    )?;
    match action {
        3 => return check.equal("accepted visitor reads", true, false),
        4 => (),
        5 => return check.accept("close", factory.close(found)),
        _ => unreachable!(),
    }
    let epoch = progress[1];
    let mut state = [0; 3];
    let mut live = Some(found);
    let mut model = Some(expected);
    let mut current = None;
    let mut entries = Vec::new();
    let mut probes = KeyLoans::default();
    let mut op = 0;
    loop {
        op = sc_k::sc_finish(&mut state, steps as u64, entries.len() as u64, op).unwrap();
        check.step = state[0] as usize;
        let named = |cmd| sc_k::sc_target(epoch, cmd).unwrap();
        let invalid = Refusal::KeyOutOfBounds { bytes: 0 };
        match op {
            0 => return Ok(()),
            1..=4 => {
                let mut prefix = [0; 13];
                let mut p = [0; 4];
                assert!(sc_k::sc_invalid(op, &mut p, &mut prefix).unwrap());
                let key = if p[2] == 2 {
                    prefix.to_vec()
                } else {
                    vec![0; p[0] as usize]
                };
                let request = if p[1] == u32::MAX {
                    Operation::Delete(key)
                } else {
                    Operation::Put(key, vec![0; p[1] as usize])
                };
                let reason = match p[2] {
                    1 => Refusal::KeyOutOfBounds {
                        bytes: p[3] as usize,
                    },
                    2 => Refusal::ReservedKey,
                    3 => Refusal::BatchOutOfBounds,
                    _ => unreachable!(),
                };
                check.equal("invalid batch", Err(reason), build(vec![request]))?;
            }
            5 => check.equal("invalid get", Err(invalid), live.as_ref().unwrap().get(&[]))?,
            6 => check.equal(
                "invalid get_many",
                Err(invalid),
                live.as_ref()
                    .unwrap()
                    .get_many(&[&[sc_k::sc_probe(op).unwrap() as u8], &[]]),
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
            8 => check.answers(
                "before close",
                rows(model.as_ref().unwrap(), ALL, usize::MAX),
                rows(live.as_ref().unwrap(), ALL, usize::MAX),
            )?,
            9 => check.accept("close", factory.close(live.take().unwrap()))?,
            10 => check.accept("reference close", reference.close(model.take().unwrap()))?,
            11 => live = Some(check.accept("reopen", factory.open(dir, named(0)))?),
            12 => model = Some(check.accept("reference reopen", reference.open(dir, named(0)))?),
            13 => {
                entries = check.accept(
                    "reference after reopen",
                    rows(model.as_ref().unwrap(), ALL, usize::MAX),
                )?
            }
            14 => check.equal(
                "after reopen",
                &entries,
                &check.accept(
                    "range after reopen",
                    rows(live.as_ref().unwrap(), ALL, usize::MAX),
                )?,
            )?,
            15 => {
                let extra = [sc_k::sc_probe(op).unwrap() as u8];
                let key = entries
                    .get(state[2] as usize)
                    .map_or(&extra[..], |r| r.0.as_slice());
                probes.append(key);
                check.answers(
                    "get after reopen",
                    model.as_ref().unwrap().get(key),
                    live.as_ref().unwrap().get(key),
                )?;
            }
            16 => {
                let keys = probes.keys();
                check.answers(
                    "get_many after reopen",
                    model.as_ref().unwrap().get_many(&keys),
                    live.as_ref().unwrap().get_many(&keys),
                )?;
            }
            17 => check.space(model.as_ref().unwrap())?,
            18 => check.space(live.as_ref().unwrap())?,
            19 => current = Some(check.accept("open maximal epoch", factory.open(dir, named(2)))?),
            20 => check.equal(
                "lower epoch open",
                Some(Refusal::Superseded {
                    requested: named(3),
                    recorded: named(2),
                }),
                factory.open(dir, named(3)).err(),
            )?,
            21 => check.accept("close previous writer", factory.close(live.take().unwrap()))?,
            22 => check.accept(
                "close current writer",
                factory.close(current.take().unwrap()),
            )?,
            23 => check.accept("destroy", factory.destroy(dir))?,
            24 => live = Some(check.accept("open after destroy", factory.open(dir, named(4)))?),
            25 => check.equal(
                "destroy empties store",
                Vec::new(),
                check.accept(
                    "read after destroy",
                    rows(live.as_ref().unwrap(), ALL, usize::MAX),
                )?,
            )?,
            26 => check.equal(
                "get after destroy",
                Ok(None),
                live.as_ref()
                    .unwrap()
                    .get(&[sc_k::sc_probe(op).unwrap() as u8]),
            )?,
            27 => check.space(live.as_ref().unwrap())?,
            28 => check.accept("close after destroy", factory.close(live.take().unwrap()))?,
            _ => unreachable!(),
        }
    }
}
