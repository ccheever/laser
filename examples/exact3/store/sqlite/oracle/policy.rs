// Compiled inside a private copy of native.rs to observe private outcomes.
fn status(error: Refusal) -> u32 {
    match error {
        Refusal::Full => 6,
        Refusal::Busy => 5,
        Refusal::HostFailure(_) => 7,
        Refusal::CannotRecover(_) => 13,
        Refusal::NotAByteStore => 9,
        Refusal::UnsupportedFormat { .. } => 10,
        Refusal::Superseded { .. } => 4,
        Refusal::KeyOutOfBounds { .. } => 1,
        Refusal::ReservedKey => 2,
        _ => panic!("{error:?}"),
    }
}
fn literal(b: &[u8]) -> String {
    let hex: String = b.iter().map(|x| format!("\\x{x:02x}")).collect();
    format!("b\"{hex}\"")
}
pub fn vectors() {
    // Read the original stage and error strings in definition order. Keep
    // repeated messages at their first use, the same as the K table.
    let stock = include_str!("native.rs").split("// Compiled inside a private copy").next().unwrap();
    for (first, call) in [(1, "stage("), (40, "damaged(")] {
        let mut seen = Vec::new();
        for part in stock.split(call).skip(1) {
            let Some(text) = part.strip_prefix('"').and_then(|s| s.split('"').next()) else { continue };
            if !seen.contains(&text) {
                let id = first + seen.len();
                println!("policy sq_label_test(id: {id}, detail: b\"\", expected: {})", literal(text.as_bytes()));
                seen.push(text);
            }
        }
    }
    for (id,detail,error) in [
        (60, "", published(Refusal::Full)),
        (61, "quota", unknown_outcome(std::io::Error::new(std::io::ErrorKind::StorageFull, "quota"))),
        (61, "Λ", unknown_outcome(std::io::Error::new(std::io::ErrorKind::QuotaExceeded, "Λ"))),
    ] {
        let Refusal::HostFailure(message) = error else {panic!("{error:?}")};
        println!("policy sq_label_test(id: {id}, detail: {}, expected: {})", literal(detail.as_bytes()),literal(message.as_bytes()));
    }
    for (live,names) in [(false, STAGED), (true, [WAL, SIDECARS[1], SIDECARS[2], FILE])] {
        for (slot,name) in names.into_iter().enumerate() {
            println!("policy sq_path_test(live: {live}, slot: {slot}, expected: {})",literal(name.as_bytes()));
        }
    }
    for (id, sql) in [CREATE_KEYS, CREATE_BODIES, KEY_GET, BODY_GET, PUT, PUT_INLINE,
        OLD_ID, DELETE, BODY_INSERT, BODY_UPDATE, BODY_DELETE, PASSIVE, TRUNCATE,
        GET, "", "", RANGE_SQL[0], RANGE_SQL[1]].into_iter().enumerate() {
        if !sql.is_empty() {
            println!("policy sq_query_test(id: {id}, expected: {})",literal(sql.as_bytes()));
        }
    }
    use exact_store_api::Operation;
    use rusqlite::trace::{TraceEvent, TraceEventCodes};
    use std::sync::{Arc, Mutex};
    for (page, reserve) in [
        (4096, 0),
        (4096, 32),
        (8192, 0),
        (4096, 3992),
        (4096, -1),
        (4096, 4096),
        (4096, 4097),
    ] {
        let n = match local_payload(page, reserve) {
            Ok(n) => n as i64,
            Err(Refusal::CannotRecover(reason)) if reason.contains("no local") => -1,
            Err(_) => 0,
        };
        println!("policy sq_payload(page: {page}, reserve: {reserve})=={n}");
    }
    for (a, v) in [
        (0, 2),
        (APPLICATION_ID, 1),
        (APPLICATION_ID, 2),
        (APPLICATION_ID, 3),
    ] {
        let r = check_format(a, v).err().map_or(0, status);
        println!("policy sq_format(application: {a}, version: {v})=={r}");
    }
    for code in [5, 6, 9, 10, 11, 13, 14, 3, 8, 1, 261] {
        let err = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None);
        println!("policy sq_sqlite({code})=={}", status(sqlite_refusal(err)));
    }
    for err in [Refusal::Full, Refusal::Busy] {
        println!(
            "policy sq_published({})=={}",
            status(err.clone()),
            status(published(err))
        );
    }
    for k in [&[][..], EPOCH_KEY, b"k"] {
        let r = validate_key(k).err().map_or(0, status);
        println!("policy sq_key({})=={r}", literal(k));
    }
    for lo in [Bound::Excluded(&b"k"[..]), Bound::Included(&b"k"[..])] {
        let r = Range {
            lo,
            hi: Bound::Included(b"k"),
            reverse: false,
            limit: 1,
        };
        println!(
            "policy sq_range(lo: b\"k\", hi: b\"k\", left: {}, right: 1, positive: true)=={}",
            if matches!(lo, Bound::Excluded(_)) {
                2
            } else {
                1
            },
            if r.has_entries().unwrap() { 0 } else { 3 }
        );
    }
    let dir = tempfile::tempdir().unwrap();
    let mut store = SqliteDirectory::open_exclusive(dir.path(), 1).unwrap();
    let db = &mut store.db;
    for n in [0, 1, 256, u64::MAX - 1, u64::MAX] {
        println!(
            "policy sq_epoch({n})=={}",
            next_epoch(n).unwrap_or_default()
        );
        for requested in [0, 1, u64::MAX] {
            let code = advancing(requested, n).map_or_else(status, u32::from);
            println!("policy sq_advance(requested: {requested}, recorded: {n})=={code}");
        }
        for stamp in [0, 1] {
            write_epoch(db, n, stamp).unwrap();
            let b: Vec<u8> = db.query_row(KEY_GET, [EPOCH_KEY], |r| r.get(0)).unwrap();
            let (epoch, actual) = read_epoch(db).unwrap();
            println!("policy sq_stamp_test(epoch: {epoch}, stamp: {stamp}, expected: {}, actual: {actual})",literal(&b));
        }
    }
    let page = scalar::<u32>(db, "PRAGMA page_size").unwrap();
    for (reserved, limit) in [(false, store.wal_limit), (true, store.edit_limit)] {
        println!("policy sq_wal_limit(page: {page}, reserved: {reserved})=={limit}");
    }
    for (busy, log, done) in [(0, 1, 1), (0, 2, 1), (1, 0, 0)] {
        let owed = checkpoint(db, &format!("SELECT {busy},{log},{done}")).unwrap();
        println!(
            "policy sq_owed(busy: {}, log: {log}, done: {done})=={owed}",
            busy != 0
        );
    }
    let file = dir.path().join(FILE);
    let b = header(&file).unwrap().unwrap();
    println!(
        "policy sq_header_test(b: {}, version: {})",
        literal(&b),
        store_version(&file).unwrap().unwrap()
    );
    let path = dir.path().join(STAGED_JOURNAL);
    for size in [0u32, 1, 3, 4096] {
        let mut b = vec![0; 24];
        b[20..].copy_from_slice(&size.to_be_bytes());
        for tag in [JOURNAL_MAGIC, [0; 8], [1; 8]] {
            b[..8].copy_from_slice(&tag);
            fs::write(&path, &b).unwrap();
            println!(
                "policy sq_staged(b: {}, journal: true)=={}",
                literal(&b),
                validate_staging(dir.path()).is_ok()
            );
        }
    }
    let temp = tempfile::tempdir().unwrap();
    let mut mem = Connection::open_in_memory().unwrap();
    for (count, len) in [(32, 1), (33, 1), (1, 65535), (1, 65536)] {
        let batch =
            Batch::new((0..count).map(|id| Operation::Put(vec![id], vec![1; len]))).unwrap();
        for wal in [32, 33, 65] {
            File::create(temp.path().join(WAL))
                .unwrap()
                .set_len(wal)
                .unwrap();
            let yes = admitted(&mut mem, temp.path(), 32, Some((64, &batch))).is_ok();
            println!("policy sq_admit(wal: {wal}, limit: 32, reserve: 64, count: {count}, bytes: {})=={yes}",count as usize*(len+1));
        }
    }
    let trace = Arc::new(Mutex::new(Vec::new()));
    let output = trace.clone();
    db.trace_v2(
        TraceEventCodes::SQLITE_TRACE_STMT,
        Some(move |e: TraceEvent<'_>| {
            if let TraceEvent::Stmt(_, sql) = e {
                let action = match sql {
                    PUT_INLINE => 1,
                    DELETE => 2,
                    OLD_ID => 3,
                    PUT => 5,
                    BODY_DELETE => 6,
                    BODY_UPDATE => 7,
                    BODY_INSERT => 8,
                    _ => return,
                };
                output.lock().unwrap().push(action);
            }
        }),
    )
    .unwrap();
    for n in [0, 4096, 5003, 1, 4096, u32::MAX, u32::MAX] {
        let op = if n == u32::MAX {
            Operation::Delete(vec![1])
        } else {
            Operation::Put(vec![1], vec![9; n as usize])
        };
        let batch = Batch::new([op]).unwrap();
        let tx = db.transaction().unwrap();
        write_entries(&tx, &batch, store.local_payload).unwrap();
        tx.commit().unwrap();
        let mut v = trace.lock().unwrap();
        assert!(!v.is_empty());
        println!("policy sq_write_test(n: {n}, expected: {})", literal(&v));
        v.clear();
    }
    let sizes =
        [WAL, FILE, SIDECARS[1], SIDECARS[2]].map(|name| file_bytes(dir.path(), name).unwrap());
    println!(
        "policy sq_space(wal: {}, db: {}, shm: {}, journal: {})=={}",
        sizes[0],
        sizes[1],
        sizes[2],
        sizes[3],
        store.space().unwrap().disk
    );
}

pub fn maintenance() {
    use rusqlite::trace::{TraceEvent, TraceEventCodes};
    use std::sync::{Arc, Mutex};
    let temp = tempfile::tempdir().unwrap();
    let mut store = SqliteDirectory.open(temp.path(), 1).unwrap();
    let action = Arc::new(Mutex::new(0));
    let observed = action.clone();
    store
        .db
        .trace_v2(
            TraceEventCodes::SQLITE_TRACE_STMT,
            Some(move |e: TraceEvent<'_>| {
                if let TraceEvent::Stmt(_, sql) = e {
                    *observed.lock().unwrap() = match sql {
                        PASSIVE => 1,
                        TRUNCATE => 2,
                        _ => return,
                    };
                }
            }),
        )
        .unwrap();
    for limit in [u64::MAX, 0, 0] {
        store.wal_limit = limit;
        let wal = file_bytes(temp.path(), WAL).unwrap();
        *action.lock().unwrap() = 0;
        store.maintain().unwrap();
        println!(
            "policy sq_checkpoint(wal: {wal}, limit: {limit})=={}",
            *action.lock().unwrap()
        );
        if limit == u64::MAX {
            store.commit(&Batch::default(), Durability::Strict).unwrap();
        }
    }
}
