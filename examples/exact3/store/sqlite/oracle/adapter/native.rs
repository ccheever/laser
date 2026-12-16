use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use exact_store_api::{
    Admission, Batch, Bound, Durability, EmptyStore, Epoch, OpenDecision, Range, Refusal, Space,
    Store, StoreDirectory, StoreRead, Value, MAX_KEY_BYTES, RESERVED_PREFIX as EPOCH_KEY,
};
use rusqlite::types::ValueRef;
use rusqlite::TransactionBehavior::Immediate;
use rusqlite::{
    params, Connection, FileControl, OpenFlags, OptionalExtension, Params, Statement, Transaction,
    TransactionState,
};

mod kind;

#[cfg(test)]
const FILE: &str = "store.sqlite";
#[cfg(test)]
const LOCK: &str = "store.sqlite-lock";
#[cfg(test)]
const STAGED_JOURNAL: &str = "store.sqlite-new-journal";
#[cfg(test)]
const STAGED: [&str; 4] = [
    "store.sqlite-new",
    "store.sqlite-new-wal",
    "store.sqlite-new-shm",
    STAGED_JOURNAL,
];
#[cfg(test)]
const WAL: &str = "store.sqlite-wal";
#[cfg(test)]
const SIDECARS: [&str; 3] = [WAL, "store.sqlite-shm", "store.sqlite-journal"];
// Rusqlite's Connection is not Sync, so the handle needs no per-connection mutex.
const RW: OpenFlags = OpenFlags::SQLITE_OPEN_READ_WRITE.union(OpenFlags::SQLITE_OPEN_NO_MUTEX);
#[cfg(test)]
const KEY_GET: &str = "SELECT v FROM kv WHERE k = ?1";
#[cfg(test)]
const BODY_GET: &str = "SELECT v FROM bodies WHERE id = ?1";
#[cfg(test)]
const PUT: &str = "INSERT OR REPLACE INTO kv (k,v) VALUES (?1,?2)";
#[cfg(test)]
const PUT_INLINE: &str = "INSERT INTO kv (k,v) VALUES (?1,?2)
    ON CONFLICT(k) DO UPDATE SET v=excluded.v WHERE typeof(kv.v)='blob'";
#[cfg(test)]
const DELETE: &str =
    "DELETE FROM kv WHERE k=?1 RETURNING CASE WHEN typeof(v)='blob' THEN NULL ELSE v END";
const APPLICATION_ID: u32 = u32::from_be_bytes(*b"EXST");
#[cfg(test)]
const FORMAT: u32 = 2;
#[cfg(test)]
const MAX_WAL_PAGES: u64 = 256;
#[cfg(test)]
const EDIT_ENTRIES: usize = 32;
#[cfg(test)]
const EDIT_BYTES: usize = 64 * 1_024;
#[cfg(test)]
const WAL_HEADER: u64 = 32;
#[cfg(test)]
const FRAME_HEADER: u64 = 24;
#[cfg(test)]
const PASSIVE: &str = "PRAGMA wal_checkpoint(PASSIVE)";
#[cfg(test)]
const TRUNCATE: &str = "PRAGMA wal_checkpoint(TRUNCATE)";

pub struct Sqlite {
    // Drop the database before releasing the directory lease.
    db: Connection,
    handle: sq_k::SqHandle,
    failure: Option<Refusal>,
    // Stock tests can write the external enum directly to simulate a pragma.
    #[cfg(test)]
    durability: Durability,
    dir: PathBuf,
    lease: Lease,
}

// Stock tests address the original private fields, including writable
// WAL limits. These are the fields of the actual generated record.
#[cfg(test)]
impl std::ops::Deref for Sqlite {
    type Target = sq_k::SqHandle;

    fn deref(&self) -> &Self::Target {
        &self.handle
    }
}

#[cfg(test)]
impl std::ops::DerefMut for Sqlite {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.handle
    }
}

pub struct SqliteDirectory;

impl SqliteDirectory {
    /// Opens a store as the sole handle to its directory.
    /// Returns Busy while any other handle holds the directory lease.
    pub fn open_exclusive(dir: &Path, epoch: Epoch) -> Result<Sqlite, Refusal> {
        open_selected(dir, Some(epoch), OpenMode::Reserved, |_| {})
    }

    /// As `open_next_when`, with the room `open_exclusive` reserves for edits, the
    /// returned handle keeping the lease the check ran under.
    pub fn open_next_reserved_when(
        dir: &Path,
        admit: &mut Admission<'_>,
    ) -> Result<Option<(Sqlite, Epoch)>, Refusal> {
        open_next_checked(dir, OpenMode::Reserved, admit)
    }

    /// Opens a shareable connection for callers that need concurrent SQLite snapshots.
    /// An exclusive directory lease, including one from `open_next`, still returns Busy.
    pub fn open_shared(dir: &Path, epoch: Epoch) -> Result<Sqlite, Refusal> {
        open_selected(dir, Some(epoch), OpenMode::Shared, |_| {})
    }
}

impl StoreDirectory for SqliteDirectory {
    type Handle = Sqlite;

    /// Refuses Busy while any other handle holds the directory lease.
    fn open(&self, dir: &Path, epoch: Epoch) -> Result<Sqlite, Refusal> {
        open_selected(dir, Some(epoch), OpenMode::Exclusive, |_| {})
    }

    /// Refuses Busy before opening the database and keeps the lease in the returned handle.
    fn open_next(&self, dir: &Path) -> Result<(Sqlite, Epoch), Refusal> {
        let store = open_selected(dir, None, OpenMode::Exclusive, |_| {})?;
        let epoch = store.handle.epoch;
        Ok((store, epoch))
    }

    fn open_next_when(
        &self,
        dir: &Path,
        admit: &mut Admission<'_>,
    ) -> Result<Option<(Sqlite, Epoch)>, Refusal> {
        open_next_checked(dir, OpenMode::Exclusive, admit)
    }

    fn close(&self, store: Sqlite) -> Result<(), Refusal> {
        let Sqlite { db, mut lease, .. } = store;
        let mut connection = Some(db);
        let (mut first, mut second) = (Ok(()), Ok(()));
        let mut op = 0;
        loop {
            op = sq_k::sq_close(op, first.is_err() as u32, second.is_err() as u32).unwrap();
            match op {
                3 => first = close(connection.take().unwrap()),
                4 => second = lease.release(),
                1 => return first,
                2 => return second,
                _ => return Ok(()),
            }
        }
    }

    /// The caller closes all handles before destroying the directory.
    fn destroy(&self, dir: &Path) -> Result<(), Refusal> {
        destroy_store(dir)
    }
}

fn leave_wal(path: &Path) -> Result<(), Refusal> {
    let db = connect(path, RW)?;
    set_journal(&db, query_text(19).text(), false).and_then(|()| close(db))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OpenMode {
    Shared,
    Exclusive,
    Reserved,
}

fn open_selected(
    dir: &Path,
    requested: Option<Epoch>,
    mode: OpenMode,
    stage: impl Fn(&str),
) -> Result<Sqlite, Refusal> {
    open_with_reserve(dir, requested, mode, stage, reserved)
}

fn open_next_checked(
    dir: &Path,
    mode: OpenMode,
    admit: &mut Admission<'_>,
) -> Result<Option<(Sqlite, Epoch)>, Refusal> {
    let opened = open_admitted(dir, None, mode, |_| {}, reserved, Some(admit))?;
    Ok(opened.map(|store| {
        let epoch = store.handle.epoch;
        (store, epoch)
    }))
}

fn reserved(db: &Connection) -> Result<i32, Refusal> {
    let mut reserved = -1;
    db.file_control(Some("main"), FileControl::ReserveBytes(&mut reserved))
        .refusal()?;
    Ok(reserved)
}

fn open_with_reserve(
    dir: &Path,
    requested: Option<Epoch>,
    mode: OpenMode,
    stage: impl Fn(&str),
    reserve: impl FnOnce(&Connection) -> Result<i32, Refusal>,
) -> Result<Sqlite, Refusal> {
    open_admitted(dir, requested, mode, stage, reserve, None)
        .map(|opened| opened.expect("an unchecked open cannot decline"))
}

include!("open.rs");

/// The store's two tables, as this format makes them.
fn check_schema(db: &Connection) -> Result<(), Refusal> {
    let valid: bool = db
        .query_row(
            query_text(14).text(),
            [query_text(0).text(), query_text(1).text()],
            |row| row.get(0),
        )
        .refusal()?;
    match valid {
        true => Ok(()),
        false => Err(damaged(notice(41).text())),
    }
}

/// A refusal once a reopen may find the store: space is no longer a definite answer, and
/// the outcome is unknown.
fn published(error: Refusal) -> Refusal {
    match error {
        Refusal::Full if sq_k::sq_published(6).unwrap() == 7 => {
            Refusal::HostFailure(notice(60).text().into())
        }
        error => error,
    }
}

fn admission_reader(path: &Path) -> Result<Connection, Refusal> {
    connect_as(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        true,
    )
}
fn connect(path: &Path, flags: OpenFlags) -> Result<Connection, Refusal> {
    connect_as(path, flags, false)
}
fn connect_as(path: &Path, flags: OpenFlags, admission: bool) -> Result<Connection, Refusal> {
    let mut op = 0;
    let mut error = None;
    let mut db = None;
    loop {
        op = sq_k::sq_connect(op, admission, error.is_some()).unwrap();
        match op {
            0 => return Ok(db.unwrap()),
            6 => return Err(error.unwrap()),
            _ => (),
        }
        let call = match op {
            1 => Connection::open_with_flags_and_vfs(
                path,
                flags,
                if cfg!(windows) {
                    "win32-none"
                } else {
                    "unix-none"
                },
            )
            .map(|d| db = Some(d)),
            2 => Connection::open_with_flags(path, flags).map(|d| db = Some(d)),
            3 => db.as_ref().unwrap().busy_timeout(std::time::Duration::ZERO),
            4 => db.as_ref().unwrap().execute_batch(query_text(18).text()),
            5 => db.as_ref().unwrap().execute_batch(query_text(15).text()),
            _ => unreachable!(),
        };
        error = call.err().map(sqlite_refusal);
    }
}

fn local_payload(page_size: u32, reserved: i32) -> Result<usize, Refusal> {
    match sq_k::sq_payload(page_size, reserved).unwrap() {
        0 => Err(damaged(notice(43).text())),
        -1 => Err(damaged(notice(44).text())),
        n => Ok(n as usize),
    }
}

/// Makes the staged database a store and publishes it.
include!("transactions.rs");

fn set_journal(db: &Connection, pragma: &str, wal: bool) -> Result<(), Refusal> {
    let current: String = scalar(db, pragma)?;
    sq_k::sq_journal(wal, current.as_bytes())
        .unwrap()
        .then_some(())
        .ok_or(Refusal::Busy)
}

fn close(db: Connection) -> Result<(), Refusal> {
    db.close().map_err(|(_, error)| sqlite_refusal(error))
}

struct Lease {
    file: File,
    held: bool,
}

impl Lease {
    fn create(dir: &Path) -> Result<Self, Refusal> {
        fs::create_dir_all(dir).map_err(io_refusal)?;
        Self::open(dir, true).map_err(io_refusal)
    }

    fn open(dir: &Path, create: bool) -> io::Result<Self> {
        // Keep the lease inode across destroy and across successive writers.
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(create)
            .truncate(false)
            .open(dir.join(path_text(2, 0).text()))?;
        Ok(Self { file, held: false })
    }

    fn claim(&mut self, mode: LeaseMode) -> Result<(), Refusal> {
        claim_lease(&self.file, mode)?;
        self.held = sq_k::sq_lease(self.held, true, false).unwrap();
        Ok(())
    }

    fn release(&mut self) -> Result<(), Refusal> {
        self.held = sq_k::sq_lease(self.held, false, true).unwrap();
        release_lease(&self.file)?;
        #[cfg(test)]
        tests::opening::observe_stage(notice(18).text());
        Ok(())
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        // A child can still hold a copy of the description before exec.
        if self.held {
            let _ = self.release();
        }
    }
}

enum LeaseMode {
    Exclusive,
    Shared,
}

#[cfg(target_os = "android")]
fn claim_lease(lease: &File, mode: LeaseMode) -> Result<(), Refusal> {
    use rustix::fs::{flock, FlockOperation};

    let operation = match mode {
        LeaseMode::Exclusive => FlockOperation::NonBlockingLockExclusive,
        LeaseMode::Shared => FlockOperation::NonBlockingLockShared,
    };
    flock(lease, operation).map_err(|error| io_refusal(error.into()))
}

#[cfg(not(target_os = "android"))]
fn claim_lease(lease: &File, mode: LeaseMode) -> Result<(), Refusal> {
    let result = match mode {
        LeaseMode::Exclusive => lease.try_lock(),
        LeaseMode::Shared => lease.try_lock_shared(),
    };
    result.map_err(|error| io_refusal(error.into()))
}

#[cfg(target_os = "android")]
fn release_lease(lease: &File) -> Result<(), Refusal> {
    use rustix::fs::{flock, FlockOperation};

    flock(lease, FlockOperation::Unlock).map_err(|error| io_refusal(error.into()))
}

#[cfg(not(target_os = "android"))]
fn release_lease(lease: &File) -> Result<(), Refusal> {
    lease.unlock().map_err(io_refusal)
}

fn sync_directory(dir: &Path) -> Result<(), Refusal> {
    open_directory(dir)
        .and_then(|file| file.sync_all())
        .map_err(io_refusal)
}

/// The directory sync after the staged database's rename: the store may be found on
/// reopen whatever it answers, so running out of space is of unknown outcome.
fn sync_published(dir: &Path) -> Result<(), Refusal> {
    #[cfg(test)]
    if let Some(error) = tests::opening::published_sync_fault() {
        return Err(unknown_outcome(error));
    }
    open_directory(dir)
        .and_then(|file| file.sync_all())
        .map_err(unknown_outcome)
}

/// Running out of space once the store may be found is of unknown outcome; every other
/// failure keeps its own refusal.
fn unknown_outcome(error: io::Error) -> Refusal {
    let detail = error.to_string();
    match io_refusal(error) {
        Refusal::Full if sq_k::sq_published(6).unwrap() == 7 => {
            let mut buf = vec![0; 128 + detail.len()];
            let n = sq_k::sq_notice(61, detail.as_bytes(), &mut buf).unwrap();
            assert_ne!(n, 0);
            buf.truncate(n as usize);
            Refusal::HostFailure(String::from_utf8(buf).unwrap())
        }
        refusal => refusal,
    }
}

fn open_directory(dir: &Path) -> io::Result<File> {
    #[cfg(not(windows))]
    {
        File::open(dir)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const BACKUP_SEMANTICS: u32 = 0x0200_0000;
        let mut options = OpenOptions::new();
        options.write(true).custom_flags(BACKUP_SEMANTICS);
        options.open(dir)
    }
}

fn remove_file(dir: &Path, name: &str) -> Result<(), Refusal> {
    let r = fs::remove_file(dir.join(name));
    match file_action(1, &r, true) {
        2 => Err(io_refusal(r.unwrap_err())),
        _ => Ok(()),
    }
}

fn file_action<T>(kind: u32, result: &io::Result<T>, regular: bool) -> u32 {
    let absent = result
        .as_ref()
        .is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
    sq_k::sq_file(kind, absent, result.is_err(), regular).unwrap()
}

fn header(path: &Path) -> Result<Option<Vec<u8>>, Refusal> {
    let info = fs::symlink_metadata(path);
    let len = file_action(0, &info, info.as_ref().is_ok_and(|m| m.is_file()));
    match len {
        0 => return Ok(None),
        2 => return Err(io_refusal(info.unwrap_err())),
        3 => return Err(Refusal::NotAByteStore),
        _ => (),
    }
    let mut bytes = Vec::with_capacity(len as usize);
    File::open(path)
        .map_err(io_refusal)?
        .take(len as u64)
        .read_to_end(&mut bytes)
        .map_err(io_refusal)?;
    Ok(Some(bytes))
}

fn store_version(path: &Path) -> Result<Option<u32>, Refusal> {
    let Some(bytes) = header(path)? else {
        return Ok(None);
    };
    let mut version = [0];
    match sq_k::sq_header(&bytes, &mut version).unwrap() {
        0 => Ok(Some(version[0])),
        9 => Err(Refusal::NotAByteStore),
        _ => Err(damaged(notice(45).text())),
    }
}

fn check_format(application: u32, version: u32) -> Result<(), Refusal> {
    match sq_k::sq_format(application, version).unwrap() {
        0 => Ok(()),
        10 => Err(Refusal::UnsupportedFormat { version }),
        _ => Err(Refusal::NotAByteStore),
    }
}

fn validate_key(key: &[u8]) -> Result<(), Refusal> {
    if u32::try_from(key.len()).is_err() {
        return Err(Refusal::KeyOutOfBounds { bytes: key.len() });
    }
    match sq_k::sq_key(key).unwrap() {
        0 => Ok(()),
        1 => Err(Refusal::KeyOutOfBounds { bytes: key.len() }),
        _ => Err(Refusal::ReservedKey),
    }
}
fn range_entries(r: Range<'_>) -> Result<bool, Refusal> {
    fn end(b: Bound<&[u8]>) -> (u32, &[u8]) {
        match b {
            Bound::Included(k) => (1, k),
            Bound::Excluded(k) => (2, k),
            Bound::Unbounded => (0, &[]),
        }
    }
    let (a, lo) = end(r.lo);
    let (b, hi) = end(r.hi);
    if u32::try_from(lo.len()).is_err() || u32::try_from(hi.len()).is_err() {
        if a != 0 {
            validate_key(lo)?;
        }
        validate_key(hi)?;
    }
    match sq_k::sq_range(lo, hi, a, b, r.limit > 0).unwrap() {
        0 => Ok(true),
        3 => Ok(false),
        _ => {
            if a != 0 {
                validate_key(lo)?;
            }
            validate_key(hi)?;
            unreachable!()
        }
    }
}
struct SqliteRead<'a>(&'a Connection);

impl StoreRead for SqliteRead<'_> {
    fn read(&self, key: &[u8]) -> Result<Option<Value>, Refusal> {
        validate_key(key).and_then(|()| read(self.0, key))
    }

    fn read_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
        gather(self.0, keys)
    }

    fn visit(&self, range: Range<'_>, visit: &mut Visitor<'_>) -> Result<(), Refusal> {
        if !range_entries(range)? {
            return Ok(());
        }
        let sql = query_text(sq_k::sq_scan_sql(range.reverse).unwrap());
        visit_rows(self.0, sql.text(), range, visit)
    }
}

impl Store for Sqlite {
    fn get(&self, key: &[u8]) -> Result<Option<Value>, Refusal> {
        SqliteRead(&self.db).read(key)
    }

    fn get_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
        SqliteRead(&self.db).read_many(keys)
    }

    fn range(&self, range: Range<'_>, visit: &mut Visitor<'_>) -> Result<(), Refusal> {
        SqliteRead(&self.db).visit(range, visit)
    }

    fn commit(&mut self, batch: &Batch, durability: Durability) -> Result<(), Refusal> {
        #[cfg(test)]
        {
            self.handle.strict = u32::from(self.durability == Durability::Strict);
        }
        let outcome = transact(
            &mut self.db,
            &self.dir,
            &mut self.handle,
            Some(batch),
            durability,
            &mut self.failure,
            false,
            &|_| {},
        );
        #[cfg(test)]
        {
            self.durability = if self.handle.strict != 0 {
                Durability::Strict
            } else {
                Durability::Relaxed
            };
        }
        outcome
    }

    fn maintain(&mut self) -> Result<bool, Refusal> {
        let bytes = file_bytes(&self.dir, sidecar(true, 0).text())?;
        match sq_k::sq_checkpoint(bytes, self.handle.wal_limit).unwrap() {
            0 => Ok(false),
            1 => checkpoint(&self.db, query_text(11).text()),
            _ => checkpoint(&self.db, query_text(12).text()),
        }
    }

    fn space(&self) -> Result<Space, Refusal> {
        let reclaimable = file_bytes(&self.dir, sidecar(true, 0).text())?;
        let disk = sq_k::sq_space(
            reclaimable,
            file_bytes(&self.dir, sidecar(true, 3).text())?,
            file_bytes(&self.dir, sidecar(true, 1).text())?,
            file_bytes(&self.dir, sidecar(true, 2).text())?,
        )
        .unwrap();
        Ok(Space {
            disk,
            reclaimable,
            allowance: None,
        })
    }
}

fn write_entries(tx: &Transaction<'_>, batch: &Batch, local_payload: usize) -> Result<(), Refusal> {
    let mut inline = tx.prepare_cached(query_text(5).text()).refusal()?;
    let mut delete = tx.prepare_cached(query_text(7).text()).refusal()?;
    for (key, value) in batch.entries() {
        let key_len =
            u32::try_from(key.len()).map_err(|_| Refusal::KeyOutOfBounds { bytes: key.len() })?;
        let n = value
            .map(|v| u32::try_from(v.len()))
            .transpose()
            .map_err(|_| Refusal::BatchOutOfBounds)?
            .unwrap_or(u32::MAX);
        let mut action = 0;
        let mut id = None;
        let mut answer = false;
        loop {
            action = sq_k::sq_write(action, key_len, n, local_payload as u64, answer).unwrap();
            answer = match action {
                0 => break,
                1 => inline.execute(params![key, value]).refusal()? != 0,
                2 => {
                    id = delete_key(&mut delete, key)?;
                    id.is_some()
                }
                3 | 4 => {
                    id = old_id(tx, key)?;
                    id.is_some()
                }
                5 => execute(tx, query_text(4).text(), params![key, value])? == 1,
                6 => execute(tx, query_text(10).text(), [id.unwrap()])? == 1,
                7 => execute(tx, query_text(9).text(), params![id.unwrap(), value])? == 1,
                8 => execute(tx, query_text(8).text(), [value])? == 1,
                9 => {
                    execute(
                        tx,
                        query_text(4).text(),
                        params![key, tx.last_insert_rowid()],
                    )? == 1
                }
                10 => return Err(damaged(notice(46).text())),
                11 => return Err(damaged(notice(47).text())),
                _ => unreachable!(),
            };
        }
    }
    Ok(())
}

fn delete_key(delete: &mut Statement<'_>, key: &[u8]) -> Result<Option<i64>, Refusal> {
    let mut rows = delete.query([key]).refusal()?;
    let mut op = sq_k::sq_delete(0, false).unwrap();
    let mut id = Ok(None);
    loop {
        id = match op {
            0 | 3 => return id,
            1 => rows
                .next()
                .and_then(|row| match row {
                    Some(row) => row.get(0),
                    None => Ok(None),
                })
                .refusal(),
            2 => rows.next().refusal().and(id),
            _ => unreachable!(),
        };
        op = sq_k::sq_delete(op, id.is_err()).unwrap();
    }
}

fn execute(db: &Connection, sql: &str, bindings: impl Params) -> Result<usize, Refusal> {
    db.prepare_cached(sql)
        .refusal()?
        .execute(bindings)
        .refusal()
}

fn old_id(db: &Connection, key: &[u8]) -> Result<Option<i64>, Refusal> {
    db.prepare_cached(query_text(6).text())
        .refusal()?
        .query_row([key], |row| row.get(0))
        .optional()
        .refusal()
        .map(Option::flatten)
}

fn admitted<'a>(
    db: &'a mut Connection,
    dir: &Path,
    limit: u64,
    edit: Option<(u64, &Batch)>,
) -> Result<Transaction<'a>, Refusal> {
    // A whole transaction can cross the threshold. Small strict writes on the
    // exclusive handle have room to run before the next maintenance slice.
    let tx = db.transaction_with_behavior(Immediate).refusal()?;
    let bytes = file_bytes(dir, sidecar(true, 0).text())?;
    let reserve = edit.map_or(0, |p| p.0);
    let mut action = sq_k::sq_credit(bytes, limit, reserve, false, &[]).unwrap();
    if action == 1 {
        // Marshal at most one more than the grant, including deletes.
        let mut rows = [sq_k::SqEdit::default(); 33];
        let entries = edit.unwrap().1.entries();
        let mut count = 0;
        for (row, (key, value)) in rows.iter_mut().zip(entries) {
            row.key = key.len().try_into().unwrap();
            row.value = value.map_or(0, <[u8]>::len).try_into().unwrap();
            count += 1;
        }
        action = sq_k::sq_credit(bytes, limit, reserve, true, &rows[..count]).unwrap();
    }
    if action == 0 {
        Ok(tx)
    } else {
        Err(Refusal::Busy)
    }
}

fn checkpoint(db: &Connection, pragma: &str) -> Result<bool, Refusal> {
    let mut query = db.prepare_cached(pragma).refusal()?;
    query
        .query_row([], |row| {
            let busy: bool = row.get(0)?;
            if busy {
                return Ok(sq_k::sq_owed(busy, 0, 0).unwrap());
            }
            Ok(sq_k::sq_owed(busy, row.get(1)?, row.get(2)?).unwrap())
        })
        .refusal()
}

fn file_bytes(dir: &Path, name: &str) -> Result<u64, Refusal> {
    let info = fs::metadata(dir.join(name));
    match file_action(if name == sidecar(true, 3).text() { 2 } else { 3 }, &info, true) {
        0 => Ok(0),
        1 => Ok(info.unwrap().len()),
        _ => Err(io_refusal(info.unwrap_err())),
    }
}

fn bound<'a>(bound: Bound<&'a [u8]>, open: &'a [u8]) -> (&'a [u8], bool) {
    let (tag, key) = match bound {
        Bound::Included(k) => (1, k),
        Bound::Excluded(k) => (2, k),
        Bound::Unbounded => (0, open),
    };
    match sq_k::sq_bounds(tag, !open.is_empty()).unwrap() {
        1 => (key, false),
        2 => (key, true),
        _ => (open, false),
    }
}

#[cfg(test)]
const GET: &str =
    "SELECT CASE WHEN typeof(kv.v)='integer' THEN (SELECT v FROM bodies WHERE id=kv.v)
    ELSE kv.v END FROM kv WHERE k = ?1";

#[cfg(test)]
macro_rules! range_query {
    ($order:literal, $value:literal) => {
        concat!(
            "SELECT k,",
            $value,
            " FROM kv WHERE k BETWEEN ?1 AND ?2 AND k <> ?3 ",
            "AND (?4 OR k <> ?1) AND (?5 OR k <> ?2) ORDER BY ",
            $order,
            " LIMIT ?6"
        )
    };
    ($order:literal) => {
        range_query!($order, "v")
    };
}

#[cfg(test)]
const RANGE_SQL: [&str; 2] = [range_query!("k ASC"), range_query!("k DESC")];

type Visitor<'a> = dyn FnMut(&[u8], &[u8]) -> bool + 'a;

fn visit_rows(
    db: &Connection,
    sql: &str,
    range: Range<'_>,
    visit: &mut Visitor<'_>,
) -> Result<(), Refusal> {
    let lo = bound(range.lo, &[]);
    let hi = bound(range.hi, &[255; MAX_KEY_BYTES + 1]);
    let limit = sq_k::sq_limit(range.limit as u64).unwrap();
    let mut stmt = db.prepare_cached(sql).refusal()?;
    let args = params![lo.0, hi.0, EPOCH_KEY, !lo.1, !hi.1, limit];
    let mut rows = stmt.query(args).refusal()?;
    let mut body = None;
    let mut op = sq_k::sq_visit(0, 0).unwrap();
    while op == 1 {
        let Some(row) = rows.next().refusal()? else {
            op = sq_k::sq_visit(1, 0).unwrap();
            break;
        };
        let key = row.get_ref(0).refusal()?.as_blob();
        if key.is_err() && sq_k::sq_visit(1, 4).unwrap() == 7 {
            return Err(damaged(notice(49).text()));
        }
        let key = key.unwrap();
        let cell = row.get_ref(1).refusal()?;
        let tag = match cell {
            ValueRef::Blob(_) => 1,
            ValueRef::Integer(_) => 2,
            _ => 3,
        };
        op = sq_k::sq_visit(1, tag).unwrap();
        let more = match op {
            2 => visit(key, cell.as_blob().unwrap()),
            3 => {
                let stmt = match &mut body {
                    Some(stmt) => stmt,
                    slot @ None => slot.insert(db.prepare_cached(query_text(3).text()).refusal()?),
                };
                let mut values = stmt.query([cell.as_i64().unwrap()]).refusal()?;
                let row = values.next().refusal()?;
                let cell = row.map(|r| r.get_ref(0)).transpose().refusal()?;
                let tag = match cell {
                    None => 0,
                    Some(ValueRef::Blob(_)) => 1,
                    Some(_) => 2,
                };
                op = sq_k::sq_visit(3, tag).unwrap();
                match op {
                    4 => visit(key, cell.unwrap().as_blob().unwrap()),
                    5 => return Err(damaged(notice(47).text())),
                    7 => return Err(damaged(notice(49).text())),
                    _ => unreachable!(),
                }
            }
            _ => return Err(damaged(notice(48).text())),
        };
        op = sq_k::sq_visit(op, more as u32).unwrap();
    }
    debug_assert_eq!(op, 0);
    Ok(())
}

fn read(db: &Connection, key: &[u8]) -> Result<Option<Value>, Refusal> {
    let mut get = db.prepare_cached(query_text(13).text()).refusal()?;
    get.query_row([key], |row| row.get(0)).optional().refusal()
}

fn read_epoch(db: &Connection) -> Result<(Epoch, u8), Refusal> {
    let mut get = db.prepare_cached(query_text(2).text()).refusal()?;
    let value: Option<Value> = get
        .query_row([EPOCH_KEY], |row| row.get(0))
        .optional()
        .refusal()?;
    let mut epoch = [0];
    let stamp = sq_k::sq_read_epoch(value.as_deref().unwrap_or_default(), &mut epoch).unwrap();
    if stamp < 2 {
        return Ok((epoch[0], stamp as u8));
    }
    Err(damaged(notice(50).text()))
}

fn write_epoch(db: &Connection, epoch: Epoch, stamp: u8) -> Result<(), Refusal> {
    let mut value = [0; 9];
    assert!(sq_k::sq_write_epoch(epoch, stamp, &mut value).unwrap());
    let mut put = db.prepare_cached(query_text(4).text()).refusal()?;
    put.execute(params![EPOCH_KEY, value]).refusal().map(|_| ())
}

fn scalar<T: rusqlite::types::FromSql>(db: &Connection, sql: &str) -> Result<T, Refusal> {
    db.query_row(sql, [], |row| row.get(0)).refusal()
}

trait Checked<T> {
    fn refusal(self) -> Result<T, Refusal>;
}

impl<T> Checked<T> for rusqlite::Result<T> {
    fn refusal(self) -> Result<T, Refusal> {
        self.map_err(sqlite_refusal)
    }
}

fn damaged(reason: &str) -> Refusal {
    Refusal::CannotRecover(reason.into())
}

fn sqlite_refusal(error: rusqlite::Error) -> Refusal {
    let code = error.sqlite_error().map_or(0, |e| e.extended_code as u32);
    match sq_k::sq_sqlite(code).unwrap() {
        6 => Refusal::Full,
        5 => Refusal::Busy,
        7 => Refusal::HostFailure(error.to_string()),
        _ => Refusal::CannotRecover(error.to_string()),
    }
}

fn io_refusal(error: io::Error) -> Refusal {
    let kind = match error.kind() {
        io::ErrorKind::QuotaExceeded => 1,
        io::ErrorKind::StorageFull => 2,
        io::ErrorKind::WouldBlock => 3,
        io::ErrorKind::PermissionDenied => 4,
        _ => 0,
    };
    match sq_k::sq_io(kind).unwrap() {
        6 => Refusal::Full,
        5 => Refusal::Busy,
        8 => Refusal::AccessDenied(error.to_string()),
        _ => Refusal::HostFailure(error.to_string()),
    }
}

// A temporary loan lasts through the host call. Only SQLite retains a
// prepared statement. Rust keeps no table or cache of production SQL.
struct Text {
    bytes: [u8; 256],
    len: u32,
}

impl Text {
    fn text(&self) -> &str {
        assert_ne!(self.len, 0);
        std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap()
    }
}

fn query_text(id: u32) -> Text {
    let mut bytes = [0; 256];
    let len = sq_k::sq_sql(id, &mut bytes).unwrap();
    Text { bytes, len }
}

fn notice(id: u32) -> Text {
    let mut bytes = [0; 256];
    let len = sq_k::sq_notice(id, &[], &mut bytes).unwrap();
    Text { bytes, len }
}

fn sidecar(live: bool, slot: u32) -> Text {
    path_text(u32::from(live), slot)
}

fn path_text(group: u32, slot: u32) -> Text {
    let mut bytes = [0; 256];
    let len = sq_k::sq_path(group, slot, &mut bytes).unwrap();
    Text { bytes, len }
}
