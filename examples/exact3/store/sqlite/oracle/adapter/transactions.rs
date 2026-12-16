fn create(
    db: Connection,
    dir: &Path,
    epoch: Epoch,
    layout: Option<Batch>,
    stage: impl Fn(&str),
) -> Result<(), Refusal> {
    let mut op = 0;
    let mut db = Some(db);
    let mut tx = None;
    // Finish the transaction in this scope before consuming the connection.
    let mut failure = None;
    loop {
        op = sq_k::sq_create(op, layout.is_some(), failure.is_some()).unwrap();
        let step = (|| -> Result<(), Refusal> {
            match op {
                1 => stage(notice(13).text()),
                2 => tx = Some(db.as_ref().unwrap().unchecked_transaction().refusal()?),
                3 => tx
                    .as_ref()
                    .unwrap()
                    .execute_batch(query_text(0).text())
                    .refusal()?,
                4 => tx
                    .as_ref()
                    .unwrap()
                    .execute_batch(query_text(1).text())
                    .refusal()?,
                5 => tx
                    .as_ref()
                    .unwrap()
                    .execute_batch(query_text(26).text())
                    .refusal()?,
                6 => tx
                    .as_ref()
                    .unwrap()
                    .execute_batch(query_text(27).text())
                    .refusal()?,
                7 => write_epoch(tx.as_ref().unwrap(), epoch, 0)?,
                8 => {
                    let t = tx.as_ref().unwrap();
                    let page = scalar::<u32>(t, query_text(23).text())?;
                    write_entries(
                        t,
                        layout.as_ref().unwrap(),
                        local_payload(page, reserved(t)?)?,
                    )?;
                }
                9 => stage(notice(14).text()),
                10 => {
                    tx.take().unwrap().commit().refusal()?;
                    stage(notice(15).text());
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e) = step {
            failure = Some(e);
            break;
        }
        if op == 10 {
            break;
        }
    }
    drop(tx);
    loop {
        op = sq_k::sq_create(op, layout.is_some(), failure.is_some()).unwrap();
        match op {
            0 => return Ok(()),
            11 => {
                close(db.take().unwrap())?;
                stage(notice(16).text());
            }
            12 => {
                fs::rename(dir.join(sidecar(false, 0).text()), dir.join(sidecar(true, 3).text()))
                    .map_err(io_refusal)?;
                stage(notice(17).text());
            }
            99 => return Err(failure.unwrap()),
            _ => unreachable!(),
        }
    }
}

fn transact(
    db: &mut Connection,
    dir: &Path,
    handle: &mut sq_k::SqHandle,
    batch: Option<&Batch>,
    mode: Durability,
    sticky: &mut Option<Refusal>,
    advance: bool,
    stage: &impl Fn(&str),
) -> Result<(), Refusal> {
    let mut progress = sq_k::SqCommit::default();
    let mut error: Option<Refusal> = None;
    let mut db = Some(db);
    let mut tx: Option<Transaction<'_>> = None;
    loop {
        let op = sq_k::sq_transaction(
            handle,
            &mut progress,
            advance,
            batch.is_some(),
            mode == Durability::Strict,
            error.as_ref().map_or(0, code),
        )
        .unwrap();
        match op {
            0 => return Ok(()),
            9 => {
                drop(tx.take());
                continue;
            }
            10 => return Err(sticky.clone().unwrap()),
            11 => return Err(error.unwrap()),
            12 => {
                return Err(Refusal::Superseded {
                    requested: handle.epoch,
                    recorded: progress.recorded,
                })
            }
            13 => {
                *sticky = error.clone();
                return Err(error.unwrap());
            }
            _ => (),
        }
        let result = (|| -> Result<(), Refusal> {
            match op {
                1 | 2 => {
                    db.as_ref()
                        .unwrap()
                        .execute_batch(query_text(progress.pragma).text())
                        .refusal()?;
                }
                3 | 4 => {
                    let limit = sq_k::sq_budget(
                        handle.wal_limit,
                        handle.edit_limit,
                        advance,
                        batch.is_some(),
                    )
                    .unwrap();
                    let credit = if op == 4 {
                        Some((handle.edit_limit, batch.unwrap()))
                    } else {
                        None
                    };
                    tx = Some(admitted(db.take().unwrap(), dir, limit, credit)?);
                }
                5 => {
                    if advance {
                        stage(notice(9).text());
                    }
                    (progress.recorded, progress.stamp) = read_epoch(tx.as_ref().unwrap())?;
                }
                6 => write_entries(
                    tx.as_ref().unwrap(),
                    batch.unwrap(),
                    handle.local_payload as usize,
                )?,
                7 => {
                    if advance {
                        stage(notice(10).text());
                    }
                    write_epoch(tx.as_ref().unwrap(), handle.epoch, progress.stamp)?;
                }
                8 => {
                    if advance {
                        stage(notice(11).text());
                    }
                    tx.take().unwrap().commit().refusal()?;
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        error = result.err();
    }
}

fn gather(db: &Connection, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
    let mut cursor = sq_k::SqCursor::default();
    let mut nested = false;
    let mut tx = None;
    let mut get = None;
    let mut answers = Vec::new();
    let mut error = None;
    loop {
        let op = sq_k::sq_gather(&mut cursor, nested, error.is_some(), keys.len() as u64).unwrap();
        let index = cursor.index as usize;
        match op {
            0 => return Ok(answers),
            6 => return Err(error.unwrap()),
            _ => (),
        }
        let result = (|| -> Result<(), Refusal> {
            match op {
                1 => {
                    validate_key(keys[index])?;
                }
                2 => {
                    nested = db.transaction_state(Some("main")).refusal()? != TransactionState::None
                }
                3 => tx = Some(db.unchecked_transaction().refusal()?),
                4 => {
                    get = Some(db.prepare_cached(query_text(13).text()).refusal()?);
                }
                5 => {
                    answers.push(
                        get.as_mut()
                            .unwrap()
                            .query_row([keys[index]], |row| row.get(0))
                            .optional()
                            .refusal()?,
                    );
                }
                7 => {
                    drop(get.take());
                    tx.take().unwrap().commit().refusal()?;
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        error = result.err();
    }
}
