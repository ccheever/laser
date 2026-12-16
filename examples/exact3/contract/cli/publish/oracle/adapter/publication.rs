use crate::CompileError;
use exact_filesystem::Directory;
use serde::Deserialize;
use std::os::unix::ffi::OsStringExt;
use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    hash::BuildHasher,
    io::{self, Read},
    path::{Path, PathBuf},
};
const JOURNAL_PENDING: &str = "journal.pending";
const OWNER: &str = "exact-publication.owner";
const JOURNAL_HEADER: &[u8] = b"exact-publication-journal 1\n";

#[path = "publish_diagnostic.rs"]
pub(crate) mod diagnostic;

// Keep only native effect data pending while K requests recovery and
// lock release. Cursor slots 8, 9 and 11 record which failure to report.
struct EffectFailure(u32, String);
impl From<io::Error> for EffectFailure {
    fn from(e: io::Error) -> Self {
        Self(0, e.to_string())
    }
}
impl EffectFailure {
    fn tag(kind: u32) -> Self {
        Self(kind, String::new())
    }
    fn report(self, op: u32, files: [&Path; 3], recovery: Option<(&Path, &str)>) -> CompileError {
        let (stage, why) = recovery.unwrap_or((Path::new(""), ""));
        let stage = stage.to_string_lossy();
        let mut words = [u32::MAX; 6];
        let mut text = vec![0; self.1.len() + stage.len() + why.len() + 128];
        let n = cli_k::cli_publish_failure(
            op,
            self.0,
            self.1.as_bytes(),
            stage.as_bytes(),
            why.as_bytes(),
            recovery.is_some(),
            &mut words,
            &mut text,
        )
        .unwrap();
        assert!(n >= 0 && n as usize <= text.len());
        text.truncate(n as usize);
        diagnostic::error(words, String::from_utf8(text).unwrap(), &files)
    }
}
fn destination(path: &Path) -> Result<PathBuf, EffectFailure> {
    if path.file_name().is_none() {
        return Err(EffectFailure::tag(6));
    }
    Ok(absolute_file(path)?)
}

/// Publish a plan and its associated outputs.
pub fn publish_plan<'a>(
    output: &'a Path,
    plan: &'a [u8],
    publication: impl IntoIterator<Item = (&'a Path, Option<&'a [u8]>)>,
) -> Result<(), CompileError> {
    publish_plan_output(output, Some(plan), publication)
}
/// Preserve the primary when the optional plan is absent.
pub fn publish_plan_output<'a>(
    output: &'a Path,
    plan: Option<&'a [u8]>,
    publication: impl IntoIterator<Item = (&'a Path, Option<&'a [u8]>)>,
) -> Result<(), CompileError> {
    let input: Vec<_> = publication.into_iter().collect();
    drive(output, plan, &input, None)
}

// The host serves the current request. The two private word loans are
// written only by K. One job has its own non-escaping completion channel.
fn drive(
    output: &Path,
    plan: Option<&[u8]>,
    input: &[(&Path, Option<&[u8]>)],
    install: Option<&Path>,
) -> Result<(), CompileError> {
    let n = u32::try_from(input.len())
        .map_err(|_| EffectFailure::tag(5).report(21, [output; 3], None))?;
    let mut cursor = [0; 12];
    let mut checkpoint = [0; 10];
    let mut flags = vec![0; input.len() + usize::from(plan.is_some())];
    let mut stage = install.unwrap_or(Path::new("")).to_path_buf();
    let mut seen = Locks::default();
    let mut locks = Vec::new();
    let mut journal = Journal::default();
    let mut names = Vec::new();
    let mut id = String::new();
    let mut primary = PathBuf::new();
    let mut failure: Option<EffectFailure> = None;
    let mut recovery = String::new();
    let mut completion = [0u64; 9];
    let mut request = [0u64; 9];
    let mut first = true;
    loop {
        let status = cli_k::cli_store_step(
            first,
            install.is_some(),
            plan.is_some(),
            std::process::id(),
            1,
            n,
            seen.paths.len().try_into().unwrap(),
            &journal.words,
            &completion,
            &mut cursor,
            &mut flags,
            &mut request,
            &mut checkpoint,
        )
        .unwrap();
        first = false;
        if status != 4 {
            if status == 7 {
                return Err(EffectFailure::tag(5).report(21, [output; 3], None));
            }
            assert_eq!(checkpoint[9], 1);
            if status == 1 {
                let index = cursor[9] as usize;
                let given = input.get(index).map_or(output, |v| v.0);
                let lock = seen.paths.get(index).map_or(output, PathBuf::as_path);
                return Err(failure.unwrap().report(
                    cursor[8],
                    [output, given, lock],
                    (checkpoint[8] != 0).then_some((&stage, &recovery)),
                ));
            }
            assert_eq!(status, 0);
            return Ok(());
        }
        let op = request[3];
        let i = request[4] as usize;
        let given = |j| input.get(j).copied().unwrap_or((output, plan));
        let result = (|| -> Result<(), EffectFailure> {
            match op {
                21 => {
                    primary = destination(output)?;
                    stage = publication_path(&primary, ".exact-publication");
                }
                22 => {
                    let absolute = destination(given(i).0)?;
                    if !seen.insert(absolute.clone()) {
                        return Err(EffectFailure::tag(1));
                    }
                    names.push(absolute);
                }
                23 => {
                    id = publication_id(&stage);
                    seen.insert(primary.clone());
                    if let Some((_, prior)) = read_journal(&stage)? {
                        for j in 0..prior.len() {
                            seen.insert(prior.path(j).to_owned());
                        }
                    }
                }
                24 => locks.push(lock_output(&seen.paths[i])?),
                25 | 41 => recover(&stage, &seen)?,
                26 => {
                    let abs = &names[i];
                    let had = match fs::symlink_metadata(abs) {
                        Ok(m) if m.is_file() => true,
                        Ok(_) => return Err(EffectFailure::tag(2)),
                        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
                        Err(e) => return Err(e.into()),
                    };
                    let label = kname(2, i, id.as_bytes()).into_string().unwrap();
                    journal.push(
                        abs.clone(),
                        abs,
                        label,
                        0,
                        Some((had, given(i).1.is_some(), abs.parent() != stage.parent())),
                    )?;
                }
                27 => fs::create_dir(&stage)?,
                28..=40 => effect(&stage, op, i, &journal, given(i))?,
                42 => {
                    assert_eq!(checkpoint[7], 1);
                    clean_committed(&stage, &journal)?;
                }
                43 => drop(locks.pop().unwrap()),
                _ => unreachable!(),
            }
            Ok(())
        })();
        completion[..3].copy_from_slice(&request[..3]);
        completion[3] = u64::from(result.is_err());
        if let Err(e) = result {
            if install.is_some() {
                return Err(e.report(op as u32, [output, given(i).0, output], None));
            }
            if op == 41 {
                recovery = e.1;
            } else if failure.is_none() {
                failure = Some(e);
            }
        }
    }
}

// The pinned private unit test constructs this literal with an empty
// journal. Its install method uses the same typed K driver as the host.
#[cfg(test)]
struct Transaction {
    stage: PathBuf,
}
#[cfg(test)]
impl Transaction {
    fn install(
        &self,
        output: &Path,
        empty: &[()],
        destinations: &[(&Path, Option<&[u8]>)],
    ) -> Result<(), CompileError> {
        assert!(empty.is_empty() && destinations.is_empty());
        drive(output, None, destinations, Some(&self.stage))
    }
}
fn kname(kind: u32, i: usize, name: &[u8]) -> OsString {
    let mut buf = vec![0; name.len() + 64];
    let n = cli_k::cli_publish_name(kind, i.try_into().unwrap(), name, &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    OsString::from_vec(buf)
}
fn publication_path(path: &Path, suffix: &str) -> PathBuf {
    path.with_file_name(kname(
        u32::from(suffix.ends_with(".lock")),
        0,
        path.file_name().unwrap().as_encoded_bytes(),
    ))
}
fn owned(i: usize) -> String {
    kname(3, i, &[]).into_string().unwrap()
}
// Backing dictionaries outlive every ID in the K-owned journal image.
// Only the K admission call supplies the row and selected slot path.
#[derive(Default)]
struct Journal {
    paths: Vec<PathBuf>,
    labels: Vec<String>,
    words: Vec<u32>,
}
impl Journal {
    fn len(&self) -> usize {
        self.words.len() / 6
    }
    fn row(&self, i: usize) -> &[u32] {
        &self.words[6 * i..6 * i + 6]
    }
    fn path(&self, i: usize) -> &Path {
        &self.paths[self.row(i)[1] as usize]
    }
    fn flags(&self, i: usize) -> u32 {
        self.row(i)[0]
    }
    fn label(&self, i: usize) -> &[u8] {
        match self.row(i)[2] {
            u32::MAX => b"",
            n => self.labels[n as usize].as_bytes(),
        }
    }
    fn slot(&self, stage: &Path, i: usize) -> PathBuf {
        let r = self.row(i);
        if r[5] != 0 {
            self.paths[r[3] as usize].with_file_name(&self.labels[r[4] as usize])
        } else {
            assert_eq!(r[3], 0);
            stage.join(kname(4, r[4] as usize, &[]))
        }
    }
    fn push(
        &mut self,
        path: PathBuf,
        canonical: &Path,
        label: String,
        decoded: u32,
        meta: Option<(bool, bool, bool)>,
    ) -> io::Result<()> {
        let id = u32::try_from(self.paths.len()).unwrap();
        let slot = if meta.is_some() || decoded & 4 != 0 {
            id
        } else {
            u32::MAX
        };
        let (had, replace, external) = meta.unwrap_or_default();
        let mut row = [u32::MAX; 6];
        let rc = cli_k::cli_store_artifact(
            &self.words,
            id,
            if path == canonical { id } else { u32::MAX },
            slot,
            decoded,
            label.as_bytes(),
            meta.is_some(),
            had,
            replace,
            external,
            &mut row,
        )
        .unwrap();
        assert!((1..=3).contains(&rc));
        match rc {
            1 => {}
            2 => {
                return Err(io::Error::other(
                    "publication journal must name canonical outputs",
                ));
            }
            3 => {
                return Err(io::Error::other(format!(
                    "publication journal names slot `{label}`, which no publication writes"
                )));
            }
            _ => unreachable!(),
        }
        self.paths.push(path);
        self.labels.push(label);
        self.words.extend(row);
        Ok(())
    }
}
fn description(journal: &Journal) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    for i in 0..journal.len().max(1) {
        let (bits, path, slot) = if journal.len() == 0 {
            (0, &[][..], &[][..])
        } else {
            (
                journal.flags(i),
                journal.path(i).as_os_str().as_encoded_bytes(),
                journal.label(i),
            )
        };
        let mut buf = vec![0; 128 + 6 * (path.len() + slot.len())];
        let n =
            cli_k::cli_publish_journal(i as u32, journal.len() as u32, bits, path, slot, &mut buf)
                .unwrap();
        if n < 0 {
            return Err(io::Error::other("path contains invalid UTF-8 characters"));
        }
        data.extend_from_slice(&buf[..n as usize]);
    }
    Ok(data)
}

fn effect(
    stage_path: &Path,
    op: u64,
    i: usize,
    journal: &Journal,
    given: (&Path, Option<&[u8]>),
) -> Result<(), EffectFailure> {
    let stage = |name: &str| stage_path.join(name);
    let slot = || journal.slot(stage_path, i);
    let r = match op {
        28 => File::create_new(stage(OWNER)).map(drop),
        29 => fs::write(stage(JOURNAL_PENDING), description(journal)?),
        30 => fs::rename(stage(JOURNAL_PENDING), stage("journal")),
        31 => match fs::create_dir(slot()) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                return Err(EffectFailure(4, slot().display().to_string()));
            }
            other => other,
        },
        32 => File::create(stage(&owned(i))).map(drop),
        33 => fs::hard_link(journal.path(i), slot().join("old")),
        34 => fs::write(slot().join("new"), given.1.unwrap()),
        35 => fs::hard_link(slot().join("new"), slot().join("install")),
        36 => File::create(stage("ready")).map(drop),
        37 => fs::rename(slot().join("install"), journal.path(i)),
        38 => fs::remove_file(journal.path(i)),
        39 => fs::remove_file(stage("ready")),
        40 => fs::remove_dir(slot()),
        _ => unreachable!(),
    };
    r.map_err(Into::into)
}
#[derive(Default)]
struct Locks {
    paths: Vec<PathBuf>,
    bytes: Vec<u8>,
    rows: Vec<u32>,
}
impl Locks {
    fn index(&self, path: &Path) -> i64 {
        let key: PathBuf = path.components().collect();
        let index = cli_k::cli_publish_lock_index(
            &self.bytes,
            &self.rows,
            key.as_os_str().as_encoded_bytes(),
        )
        .unwrap();
        assert_ne!(index, 0);
        index
    }
    fn contains(&self, path: &Path) -> bool {
        self.index(path) < 0
    }
    fn insert(&mut self, path: PathBuf) -> bool {
        let key: PathBuf = path.components().collect();
        let bytes = key.as_os_str().as_encoded_bytes();
        let start = self.bytes.len();
        let end = self.rows.len();
        self.bytes.resize(start + bytes.len(), 0);
        self.rows.resize(end + 2, 0);
        let index = cli_k::cli_publish_lock_insert(&mut self.bytes, &mut self.rows, bytes).unwrap();
        assert_ne!(index, 0);
        if index < 0 {
            self.bytes.truncate(start);
            self.rows.truncate(end);
            return false;
        }
        self.paths.insert((index - 1) as usize, path);
        true
    }
}

// Serde is consulted only after a K parse rejection. Discard each row
// immediately. No serde result can populate the publication journal.
fn typed_error(data: &[u8]) -> io::Error {
    struct Diagnostic;
    impl<'de> serde::de::Visitor<'de> for Diagnostic {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a sequence")
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
            while seq.next_element::<RejectedRow>()?.is_some() {}
            Ok(())
        }
    }
    use serde::Deserializer;
    let mut reader = serde_json::Deserializer::from_reader(data);
    match (&mut reader)
        .deserialize_seq(Diagnostic)
        .and_then(|_| reader.end())
    {
        Err(e) => e.into(),
        Ok(()) => io::Error::other("K rejected a valid publication journal"),
    }
}

fn decode(mut file: File) -> io::Result<Journal> {
    let mut data = Vec::new();
    file.read_to_end(&mut data)?;
    let mut rows = vec![0; data.len().max(5)];
    let mut dst = vec![0; data.len()];
    let mut scratch = vec![0; data.len()];
    loop {
        match cli_k::cli_publish_decode(&data, &mut rows, &mut dst, &mut scratch).unwrap() {
            -1 => rows.resize(rows.len() * 2, 0),
            -2 => return Err(typed_error(&data)),
            n => {
                let mut journal = Journal::default();
                for row in rows[..n as usize].chunks_exact(5) {
                    let text = |i: usize| {
                        let start = row[i] as usize;
                        String::from_utf8(dst[start..start + row[i + 1] as usize].to_vec()).unwrap()
                    };
                    let path = PathBuf::from(text(1));
                    let canonical = absolute_file(&path)?;
                    journal.push(path, &canonical, text(3), row[0], None)?;
                }
                return Ok(journal);
            }
        }
    }
}

// The only native storage is a dictionary of Directory objects. Stage
// path 0 and slot paths 1..=N belong to this one journal. K owns the
// path-to-handle mapping and determines when a lease can be consumed.
#[derive(Default)]
struct Handles {
    dirs: Vec<Option<Directory>>,
    image: Vec<u32>,
}
impl Handles {
    fn open(&mut self, path: &Path, id: u32) -> io::Result<bool> {
        let pair = optional((|| {
            let (parent, name) = parent_and_name(path)?;
            let directory = parent.child(name, false)?;
            Ok((parent, directory))
        })())?;
        let (p, d) = if let Some((parent, dir)) = pair {
            let p = u32::try_from(self.dirs.len()).unwrap();
            self.dirs.extend([Some(parent), Some(dir)]);
            (p, p + 1)
        } else {
            (u32::MAX, u32::MAX)
        };
        self.image.extend([0; 3]);
        let mut row = [0; 4];
        let rc = cli_k::cli_store_slot(0, id, p, d, 0, false, &mut self.image, &mut row).unwrap();
        assert!(matches!(rc, 1 | 2));
        Ok(rc == 1)
    }
    fn access(&mut self, id: u32, flags: u32, take: bool) -> (bool, [u32; 4]) {
        let mut row = [0; 4];
        let rc = cli_k::cli_store_slot(
            if take { 2 } else { 1 },
            id,
            0,
            0,
            flags,
            false,
            &mut self.image,
            &mut row,
        )
        .unwrap();
        assert!(matches!(rc, 1 | 2));
        if rc == 1 {
            assert_eq!(row[0], id);
        }
        (rc == 1, row)
    }
    fn dir(&mut self, id: u32) -> io::Result<&Directory> {
        let (live, row) = self.access(id, 0, false);
        if !live {
            return Err(io::Error::other("publication recovery is missing a slot"));
        }
        Ok(self.dirs[row[2] as usize].as_ref().unwrap())
    }
    fn remove(&mut self, id: u32, path: &Path) -> io::Result<()> {
        let (live, row) = self.access(id, 0, true);
        assert!(live);
        drop(self.dirs[row[2] as usize].take().unwrap());
        let parent = self.dirs[row[1] as usize].take().unwrap();
        missing_ok(parent.remove_dir(path.file_name().unwrap().to_str().unwrap()))
    }
}

fn read_journal(stage: &Path) -> io::Result<Option<(Handles, Journal)>> {
    let mut handles = Handles::default();
    if !handles.open(stage, 0)? {
        return Ok(None);
    }
    let journal = match handles.dir(0)?.file("journal", 0) {
        Ok(mut file) => {
            let mut header = Vec::new();
            (&mut file)
                .take(JOURNAL_HEADER.len() as u64)
                .read_to_end(&mut header)?;
            if header != JOURNAL_HEADER {
                return Err(foreign(stage, "journal"));
            }
            decode(file)?
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Journal::default(),
        Err(e) => return Err(e),
    };
    Ok(Some((handles, journal)))
}
fn foreign(stage: &Path, name: &str) -> io::Error {
    io::Error::other(format!(
        "{} holds `{name}`, which no publication wrote; move the directory aside if no publication is running",
        stage.display()
    ))
}
fn open_slots(stage: &Path, handles: &mut Handles, journal: &Journal) -> io::Result<Vec<u32>> {
    let directory = handles.dir(0)?;
    let names = directory.names()?;
    let owner = names.iter().any(|name| name == OWNER)
        && directory
            .kind(OWNER)
            .is_ok_and(|k| k.regular && !k.directory && k.len == 0);
    let mut rows: Vec<_> = (0..journal.len()).map(|i| journal.flags(i)).collect();
    if let Some(name) = names
        .iter()
        .find(|name| !cli_k::cli_publish_owned(name.as_bytes(), owner, &rows).unwrap())
    {
        return Err(foreign(stage, name));
    }
    for (i, bits) in rows.iter_mut().enumerate() {
        let id = i as u32 + 1;
        let marker = journal.row(i)[5] != 0 && identity(handles.dir(0)?, &owned(i))?.is_some();
        let request = cli_k::cli_store_slot(3, id, 0, 0, *bits, marker, &mut [], &mut []).unwrap();
        assert!(matches!(request, 1 | 2));
        if request == 1 {
            handles.open(&journal.slot(stage, i), id)?;
        }
        *bits = handles.access(id, *bits, false).1[3];
    }
    Ok(rows)
}
fn recover(stage: &Path, locked: &Locks) -> io::Result<()> {
    let Some((mut handles, journal)) = read_journal(stage)? else {
        return Ok(());
    };
    if (0..journal.len()).any(|i| !locked.contains(journal.path(i))) {
        return Err(io::Error::other(
            "publication journal changed while locking outputs; retry",
        ));
    }
    let rows = open_slots(stage, &mut handles, &journal)?;
    rollback(stage, &mut handles, &journal)?;
    clean(stage, &mut handles, &journal, &rows)
}
fn clean_committed(stage: &Path, journal: &Journal) -> io::Result<()> {
    let mut handles = Handles::default();
    if !handles.open(stage, 0)? {
        return Ok(());
    }
    let rows = open_slots(stage, &mut handles, journal)?;
    clean(stage, &mut handles, journal, &rows)
}

fn clean(stage: &Path, handles: &mut Handles, journal: &Journal, rows: &[u32]) -> io::Result<()> {
    let mut state = [0; 2];
    loop {
        let next = cli_k::cli_publish_cleanup(rows, &mut state).unwrap();
        let i = (next >> 32) as usize;
        let id = i as u32 + 1;
        match next as u32 {
            k @ 1..=4 => missing_ok(
                handles
                    .dir(id)?
                    .unlink(["old", "new", "install", "undo"][k as usize - 1]),
            )?,
            5 => handles.remove(id, &journal.slot(stage, i))?,
            6 => {
                let path = journal.slot(stage, i);
                if let Ok(true) = handles.open(&path, id) {
                    let _ = handles.remove(id, &path);
                }
            }
            7 => missing_ok(handles.dir(0)?.unlink(&owned(i)))?,
            k @ 8..=10 => missing_ok(
                handles
                    .dir(0)?
                    .unlink([JOURNAL_PENDING, "journal", OWNER][k as usize - 8]),
            )?,
            11 => return handles.remove(0, stage),
            _ => unreachable!(),
        }
    }
}
fn rollback(stage: &Path, handles: &mut Handles, journal: &Journal) -> io::Result<()> {
    let ready = identity(handles.dir(0)?, "ready")?.is_some();
    let mut actions = vec![0; journal.len()];
    let mut parents: Vec<(Directory, &str)> = Vec::new();
    let mut state = [0; 2];
    loop {
        let next = cli_k::cli_publish_recovery(&mut state, &actions, ready).unwrap();
        let i = (next >> 32) as usize;
        let id = i as u32 + 1;
        match next as u32 {
            0 => return Ok(()),
            1 => {
                let slot = handles.dir(id)?;
                let (parent, name) = parent_and_name(journal.path(i))?;
                let required = |name| {
                    identity(slot, name)?.ok_or_else(|| {
                        io::Error::other(format!(
                            "publication recovery is missing `{name}` in {}",
                            journal.slot(stage, i).display()
                        ))
                    })
                };
                let bits = journal.flags(i);
                let before = (bits & 1 != 0).then(|| required("old")).transpose()?;
                let after = (bits & 2 != 0).then(|| required("new")).transpose()?;
                let current = identity(&parent, name)?;
                let mut ids = [0; 9];
                for (j, pair) in [before, after, current].into_iter().enumerate() {
                    if let Some((dev, ino)) = pair {
                        ids[j * 3..j * 3 + 3].copy_from_slice(&[1, dev, ino]);
                    }
                }
                actions[i] = cli_k::cli_publish_restore(bits, &ids).unwrap();
                if actions[i] == 5 {
                    return Err(io::Error::other(format!(
                        "{} changed after publication started; restore the recorded output before retrying",
                        journal.path(i).display()
                    )));
                }
                parents.push((parent, name));
            }
            2 => {
                let slot = handles.dir(id)?;
                missing_ok(slot.unlink("undo"))?;
                slot.link("old", "undo")?;
                slot.rename("undo", &parents[i].0, parents[i].1)?;
                missing_ok(slot.unlink("undo"))?;
            }
            3 => missing_ok(parents[i].0.unlink(parents[i].1))?,
            4 => {
                return Err(io::Error::other(
                    "publication recovery is missing its journal",
                ));
            }
            5 => return handles.dir(0)?.unlink("ready"),
            _ => unreachable!(),
        }
    }
}
