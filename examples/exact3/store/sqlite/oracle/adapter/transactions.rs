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
                1 => stage("created"),
                2 => tx = Some(db.as_ref().unwrap().unchecked_transaction().refusal()?),
                3 => tx
                    .as_ref()
                    .unwrap()
                    .execute_batch(query_text(0))
                    .refusal()?,
                4 => tx
                    .as_ref()
                    .unwrap()
                    .execute_batch(query_text(1))
                    .refusal()?,
                5 => tx
                    .as_ref()
                    .unwrap()
                    .execute_batch(query_text(26))
                    .refusal()?,
                6 => tx
                    .as_ref()
                    .unwrap()
                    .execute_batch(query_text(27))
                    .refusal()?,
                7 => write_epoch(tx.as_ref().unwrap(), epoch, 0)?,
                8 => {
                    let t = tx.as_ref().unwrap();
                    let page = scalar::<u32>(t, query_text(23))?;
                    write_entries(
                        t,
                        layout.as_ref().unwrap(),
                        local_payload(page, reserved(t)?)?,
                    )?;
                }
                9 => stage("uncommitted"),
                10 => {
                    tx.take().unwrap().commit().refusal()?;
                    stage("committed");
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
                stage("closed");
            }
            12 => {
                fs::rename(dir.join(STAGED[0]), dir.join(FILE)).map_err(io_refusal)?;
                stage("renamed");
            }
            99 => return Err(failure.unwrap()),
            _ => unreachable!(),
        }
    }
}

fn transact(
    db: &mut Connection,
    dir: &Path,
    requested: u64,
    wal: u64,
    edit: u64,
    local: usize,
    batch: Option<&Batch>,
    previous: &mut Durability,
    mode: Durability,
    sticky: &mut Option<Refusal>,
    advance: bool,
    stage: &impl Fn(&str),
) -> Result<(), Refusal> {
    let (mut recorded, mut stamp) = (0, 0);
    let mut error: Option<Refusal> = None;
    let mut op = 0;
    let mut db = Some(db);
    let mut tx: Option<Transaction<'_>> = None;
    loop {
        op = sq_k::sq_transaction(
            op,
            advance,
            batch.is_some(),
            mode == Durability::Strict,
            *previous == Durability::Strict,
            sticky.is_some(),
            requested,
            recorded,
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
                    requested,
                    recorded,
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
                    let pragma = if op == 1 {
                        query_text(24)
                    } else {
                        query_text(25)
                    };
                    db.as_ref().unwrap().execute_batch(pragma).refusal()?;
                    *previous = mode;
                }
                3 | 4 => {
                    let limit = sq_k::sq_budget(wal, edit, advance, batch.is_some()).unwrap();
                    let credit = if op == 4 {
                        Some((edit, batch.unwrap()))
                    } else {
                        None
                    };
                    tx = Some(admitted(db.take().unwrap(), dir, limit, credit)?);
                }
                5 => {
                    if advance {
                        stage("rereading recorded epoch");
                    }
                    (recorded, stamp) = read_epoch(tx.as_ref().unwrap())?;
                }
                6 => write_entries(tx.as_ref().unwrap(), batch.unwrap(), local)?,
                7 => {
                    if advance {
                        stage("writing next epoch");
                    }
                    write_epoch(tx.as_ref().unwrap(), requested, stamp)?;
                }
                8 => {
                    if advance {
                        stage("committing next epoch");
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
    let (mut index, mut nested, mut op) = (0, false, 0);
    let mut tx = None;
    let mut get = None;
    let mut answers = Vec::new();
    let mut error = None;
    loop {
        op = sq_k::sq_gather(op, nested, error.is_some(), index as u64, keys.len() as u64).unwrap();
        match op {
            0 => return Ok(answers),
            6 => return Err(error.unwrap()),
            _ => (),
        }
        let result = (|| -> Result<(), Refusal> {
            match op {
                1 => {
                    validate_key(keys[index])?;
                    index += 1;
                }
                2 => {
                    nested = db.transaction_state(Some("main")).refusal()? != TransactionState::None
                }
                3 => tx = Some(db.unchecked_transaction().refusal()?),
                4 => {
                    get = Some(db.prepare_cached(query_text(13)).refusal()?);
                    index = 0;
                }
                5 => {
                    answers.push(
                        get.as_mut()
                            .unwrap()
                            .query_row([keys[index]], |row| row.get(0))
                            .optional()
                            .refusal()?,
                    );
                    index += 1;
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
