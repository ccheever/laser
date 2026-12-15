fn code(e: &Refusal) -> u32 {
    match e {
        Refusal::Busy => 5,
        Refusal::Full => 6,
        Refusal::HostFailure(_) => 7,
        Refusal::CannotRecover(_) => 13,
        _ => 99,
    }
}

fn opening_lease(dir: &Path, create: bool) -> Result<Option<Lease>, Refusal> {
    match Lease::open(dir, create) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_refusal(e)),
    }
}

fn staged_header(dir: &Path, i: usize) -> Result<(), Refusal> {
    let name = STAGED[i];
    if let Some(b) = header(&dir.join(name))? {
        if !sq_k::sq_staged(&b, name == STAGED_JOURNAL).unwrap() {
            return Err(Refusal::NotAByteStore);
        }
    }
    Ok(())
}

fn destroy_store(dir: &Path) -> Result<(), Refusal> {
    let mut lease = None;
    let mut state = [0; 2];
    let (mut op, mut failure, mut value) = (0, 0, 0);
    let mut last = None;
    let mut version = 0;
    let path = dir.join(FILE);
    loop {
        op = sq_k::sq_destroy(&mut state, op, failure, value).unwrap();
        let i = state[0] as usize;
        match op {
            0 => return Ok(()),
            2 => return Err(last.unwrap()),
            3 => return Err(Refusal::UnsupportedFormat { version }),
            _ => (),
        }
        let result = (|| -> Result<u64, Refusal> {
            match op {
                10 => kind::before_sqlite(dir)?,
                11 => {
                    lease = opening_lease(dir, true)?;
                    return Ok(lease.is_some() as u64);
                }
                12 => lease.as_mut().unwrap().claim(LeaseMode::Exclusive)?,
                13 => staged_header(dir, i)?,
                14 => {
                    let v = store_version(&path)?;
                    version = v.unwrap_or_default();
                    return Ok(v.map_or(1 << 32, u64::from));
                }
                15 => leave_wal(&path)?,
                16 => remove_files(dir, [STAGED[i]])?,
                17 => remove_files(dir, [[WAL, SIDECARS[1], SIDECARS[2], FILE][i]])?,
                18 => sync_directory(dir)?,
                19 => lease.as_mut().unwrap().release()?,
                _ => unreachable!(),
            }
            Ok(0)
        })();
        match result {
            Ok(v) => {
                value = v;
                failure = 0;
                last = last.filter(|_| state[1] != 0);
            }
            Err(e) => {
                failure = code(&e);
                if op != 19 || state[1] == 0 {
                    last = Some(e);
                }
            }
        }
    }
}

fn admission(decision: OpenDecision, layout: &mut Option<Batch>) -> u64 {
    match decision {
        OpenDecision::Reject => 1,
        OpenDecision::Accept => 2,
        OpenDecision::Commit(b) => {
            *layout = Some(b);
            3
        }
    }
}

fn open_admitted(
    dir: &Path,
    requested: Option<Epoch>,
    mode: OpenMode,
    stage: impl Fn(&str),
    reserve: impl FnOnce(&Connection) -> Result<i32, Refusal>,
    mut admit: Option<&mut Admission<'_>>,
) -> Result<Option<Sqlite>, Refusal> {
    let stage = |name: &str| {
        #[cfg(test)]
        tests::opening::observe_stage(name);
        stage(name);
    };
    let mut s = [0u64; 16];
    s[0] = match mode {
        OpenMode::Shared => 0,
        OpenMode::Exclusive => 1,
        OpenMode::Reserved => 2,
    };
    s[1] = requested.is_some() as u64;
    s[2] = requested.unwrap_or_default();
    s[3] = admit.is_some() as u64;
    let path = dir.join(FILE);
    let (mut lease, mut db, mut reader, mut layout) = (None, None, None, None);
    let mut reserve = Some(reserve);
    let mut parents = Vec::new().into_iter();
    let mut page = 0;
    let (mut op, mut failure, mut answer) = (0, 0, 0);
    let mut last = None;
    loop {
        op = sq_k::sq_open(&mut s, op, failure, answer).unwrap();
        let i = s[7] as usize;
        match op {
            0 => {
                return Ok(Some(Sqlite {
                    db: db.unwrap(),
                    epoch: s[2],
                    durability: Durability::Strict,
                    failure: None,
                    wal_limit: s[13],
                    edit_limit: s[14],
                    local_payload: s[15] as usize,
                    dir: dir.to_owned(),
                    lease: lease.unwrap(),
                }))
            }
            1 => return Ok(None),
            2 => return Err(last.unwrap()),
            3 => return Err(published(last.unwrap())),
            4 => return Err(damaged("database missing with a sidecar present")),
            5 => return Err(damaged("the epoch cannot advance")),
            6 => return Err(Refusal::Busy),
            7 => {
                return Err(Refusal::Superseded {
                    requested: s[2],
                    recorded: s[12],
                })
            }
            _ => (),
        }
        let completion = (|| -> Result<u64, Refusal> {
            match op {
                10 => kind::before_sqlite(dir)?,
                11 => {
                    lease = opening_lease(dir, false)?;
                    return Ok(lease.is_some() as u64);
                }
                12 | 14 | 33 => {
                    if op == 12 {
                        stage("lease absent");
                    }
                    return path.try_exists().map(u64::from).map_err(io_refusal);
                }
                13 | 24 => return Ok(admission(admit.as_mut().unwrap()(&EmptyStore), &mut layout)),
                16 => lease = Some(Lease::create(dir)?),
                17 => lease.as_mut().unwrap().claim(LeaseMode::Exclusive)?,
                18 => {
                    let version = store_version(&path)?;
                    if let Some(v) = version {
                        check_format(APPLICATION_ID, v)?;
                    }
                    return Ok(version.is_some() as u64);
                }
                19 => {
                    return dir
                        .join(SIDECARS[i])
                        .try_exists()
                        .map(u64::from)
                        .map_err(io_refusal)
                }
                20 => staged_header(dir, i)?,
                21 => {
                    let r = admission_reader(&path)?;
                    check_schema(&r)?;
                    reader = Some(r);
                }
                22 => return Ok(read_epoch(reader.as_ref().unwrap())?.0),
                23 => {
                    layout = None;
                    let decision = admit.as_mut().unwrap()(&SqliteRead(&reader.take().unwrap()));
                    return Ok(admission(decision, &mut layout));
                }
                25 | 40 => {
                    if op == 40 {
                        stage("removing staged name");
                    }
                    remove_files(dir, [STAGED[i]])?;
                }
                26 => {
                    parents = std::path::absolute(dir)
                        .map_err(io_refusal)?
                        .ancestors()
                        .skip(1)
                        .map(Path::to_owned)
                        .collect::<Vec<_>>()
                        .into_iter()
                }
                27 => {
                    let Some(parent) = parents.next() else {
                        return Ok(0);
                    };
                    let directory = open_directory(&parent);
                    #[cfg(target_os = "android")]
                    if directory
                        .as_ref()
                        .is_err_and(|e| e.kind() == io::ErrorKind::PermissionDenied)
                        && rustix::fs::access(&parent, rustix::fs::Access::WRITE_OK)
                            == Err(rustix::io::Errno::ACCESS)
                    {
                        return Ok(0);
                    }
                    match directory.and_then(|f| f.sync_all()) {
                        Ok(()) => stage("parent synced"),
                        #[cfg(not(target_os = "android"))]
                        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Ok(0),
                        Err(e) => return Err(io_refusal(e)),
                    }
                    return Ok(1);
                }
                28 => {
                    let staged = connect(&dir.join(STAGED[0]), RW | OpenFlags::SQLITE_OPEN_CREATE)?;
                    create(staged, dir, s[2], layout.take(), &stage)?;
                }
                29 => sync_published(dir)?,
                30 | 41 => {
                    if op == 41 {
                        stage("syncing directory");
                    }
                    sync_directory(dir)?;
                }
                31 => lease.as_mut().unwrap().release()?,
                32 => lease.as_mut().unwrap().claim(LeaseMode::Shared)?,
                34 => db = Some(connect(&path, RW)?),
                35 => {
                    let d = db.as_ref().unwrap();
                    let a = scalar::<i32>(d, query_text(21))?;
                    let v = scalar::<i32>(d, query_text(22))?;
                    check_format(a as u32, v as u32)?;
                }
                36 => check_schema(db.as_ref().unwrap())?,
                37 => {
                    page = scalar::<u32>(db.as_ref().unwrap(), query_text(23))?;
                    return Ok(page.into());
                }
                38 => {
                    return Ok(
                        local_payload(page, reserve.take().unwrap()(db.as_ref().unwrap())?)? as u64,
                    )
                }
                39 => {
                    stage("reading recorded epoch");
                    let epoch = read_epoch(db.as_ref().unwrap())?.0;
                    stage("recorded epoch read");
                    return Ok(epoch);
                }
                42 => {
                    stage("selecting journal");
                    set_journal(db.as_ref().unwrap(), query_text(20), "wal")?;
                }
                43 => {
                    stage("admitting epoch write");
                    let mut durability = Durability::Strict;
                    let mut sticky = None;
                    transact(
                        db.as_mut().unwrap(),
                        dir,
                        s[2],
                        s[13],
                        s[14],
                        s[15] as usize,
                        layout.as_ref(),
                        &mut durability,
                        Durability::Strict,
                        &mut sticky,
                        true,
                        &stage,
                    )?;
                }
                44 => stage("returning handle"),
                _ => unreachable!(),
            }
            Ok(0)
        })();
        match completion {
            Ok(v) => {
                answer = v;
                failure = 0;
            }
            Err(e) => {
                failure = code(&e);
                last = Some(e);
            }
        }
    }
}
