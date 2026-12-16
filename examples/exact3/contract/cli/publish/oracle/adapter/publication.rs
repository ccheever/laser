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
    let mut cursor = [0; 12];
    let n = u32::try_from(input.len())
        .map_err(|_| EffectFailure::tag(5).report(21, [output; 3], None))?;
    let status =
        cli_k::cli_publish_plan(&mut cursor, std::process::id(), 1, n, plan.is_some(), false)
            .unwrap();
    if status != 0 {
        return Err(EffectFailure::tag(5).report(21, [output; 3], None));
    }
    let mut job = Transaction {
        stage: PathBuf::new(),
    };
    let mut seen = Locks::default();
    let mut locks = Vec::new();
    let mut artifacts = Vec::new();
    let mut names = Vec::new();
    let mut id = String::new();
    let mut primary = PathBuf::new();
    let mut rows = vec![0; cursor[5] as usize];
    let mut failure: Option<EffectFailure> = None;
    let mut recovery = String::new();
    let mut completion = [0u64; 9];
    let mut request = [0u64; 9];
    loop {
        let status = cli_k::cli_publish_plan_output(
            &mut cursor,
            &rows,
            seen.paths.len().try_into().unwrap(),
            &completion,
            &mut request,
        )
        .unwrap();
        if status != 4 {
            if status == 1 {
                let index = cursor[9] as usize;
                let given = input.get(index).map_or(output, |v| v.0);
                let lock = seen.paths.get(index).map_or(output, PathBuf::as_path);
                return Err(failure.unwrap().report(
                    cursor[8],
                    [output, given, lock],
                    (cursor[11] != 0).then_some((&job.stage, &recovery)),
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
                    job.stage = publication_path(&primary, ".exact-publication");
                }
                22 => {
                    let path = given(i).0;
                    let absolute = destination(path)?;
                    if !seen.insert(absolute.clone()) {
                        return Err(EffectFailure::tag(1));
                    }
                    names.push(absolute);
                }
                23 => {
                    id = job.id();
                    seen.insert(primary.clone());
                    if let Some((_, prior)) = job.read_journal()? {
                        for a in prior {
                            seen.insert(a.path);
                        }
                    }
                }
                24 => locks.push(lock_output(&seen.paths[i])?),
                25 | 41 => job.recover(&seen)?,
                26 => {
                    let (_, bytes) = given(i);
                    let abs = &names[i];
                    let had_file = match fs::symlink_metadata(abs) {
                        Ok(m) if m.is_file() => true,
                        Ok(_) => return Err(EffectFailure::tag(2)),
                        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
                        Err(e) => return Err(e.into()),
                    };
                    let slot = (abs.parent() != job.stage.parent())
                        .then(|| kname(2, i, id.as_bytes()).into_string().unwrap());
                    let a = Artifact {
                        path: abs.clone(),
                        had_file,
                        replace: bytes.is_some(),
                        slot,
                    };
                    rows[i] = flags(&a);
                    artifacts.push(a);
                }
                27 => fs::create_dir(&job.stage)?,
                28..=40 => job.effect(op, i, &artifacts, given(i))?,
                42 => job.clean_committed(&artifacts)?,
                43 => drop(locks.pop().unwrap()),
                _ => unreachable!(),
            }
            Ok(())
        })();
        completion[..3].copy_from_slice(&request[..3]);
        completion[3] = u64::from(result.is_err());
        if let Err(e) = result {
            if op == 41 {
                recovery = e.1;
            } else if failure.is_none() {
                failure = Some(e);
            }
        }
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
fn flags(a: &Artifact) -> u32 {
    a.had_file as u32 | (a.replace as u32) << 1 | (a.slot.is_some() as u32) << 2
}
fn description(journal: &[Artifact]) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    for i in 0..journal.len().max(1) {
        let (bits, path, slot) = journal.get(i).map_or((0, &[][..], &[][..]), |a| {
            (
                flags(a),
                a.path.as_os_str().as_encoded_bytes(),
                a.slot.as_deref().unwrap_or("").as_bytes(),
            )
        });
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
impl Transaction {
    fn effect(
        &self,
        op: u64,
        i: usize,
        journal: &[Artifact],
        given: (&Path, Option<&[u8]>),
    ) -> Result<(), EffectFailure> {
        let stage = |name: &str| self.stage.join(name);
        let slot = || self.slot(i, &journal[i]);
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
            33 => fs::hard_link(&journal[i].path, slot().join("old")),
            34 => fs::write(slot().join("new"), given.1.unwrap()),
            35 => fs::hard_link(slot().join("new"), slot().join("install")),
            36 => File::create(stage("ready")).map(drop),
            37 => fs::rename(slot().join("install"), &journal[i].path),
            38 => fs::remove_file(&journal[i].path),
            39 => fs::remove_file(stage("ready")),
            40 => fs::remove_dir(slot()),
            _ => unreachable!(),
        };
        r.map_err(Into::into)
    }

    #[cfg(test)]
    fn install(
        &self,
        output: &Path,
        journal: &[Artifact],
        destinations: &[(&Path, Option<&[u8]>)],
    ) -> Result<(), CompileError> {
        let mut cursor = [0; 12];
        let rows: Vec<_> = journal.iter().map(flags).collect();
        cli_k::cli_publish_plan(&mut cursor, 1, 1, rows.len() as u32, false, true).unwrap();
        let mut reply = [0; 9];
        loop {
            let mut req = [0; 9];
            if cli_k::cli_publish_plan_output(&mut cursor, &rows, 0, &reply, &mut req).unwrap() != 4
                || req[3] >= 40
            {
                return Ok(());
            }
            let i = req[4] as usize;
            let given = destinations.get(i).copied().unwrap_or((output, None));
            self.effect(req[3], i, journal, given)
                .map_err(|e| e.report(req[3] as u32, [output, given.0, output], None))?;
            reply[..3].copy_from_slice(&req[..3]);
        }
    }
    fn clean(
        &self,
        stage: Slot,
        journal: &[Artifact],
        mut slots: Vec<Option<Slot>>,
    ) -> io::Result<()> {
        let rows: Vec<_> = journal
            .iter()
            .zip(&slots)
            .map(|(r, s)| flags(r) | ((s.is_some() as u32) << 3))
            .collect();
        let mut state = [0; 2];
        loop {
            let next = cli_k::cli_publish_cleanup(&rows, &mut state).unwrap();
            let i = (next >> 32) as usize;
            match next as u32 {
                k @ 1..=4 => missing_ok(
                    slots[i]
                        .as_ref()
                        .unwrap()
                        .directory
                        .unlink(["old", "new", "install", "undo"][k as usize - 1]),
                )?,
                5 => slots[i].take().unwrap().remove()?,
                6 => {
                    if let Ok(Some(slot)) = Slot::open(&self.slot(i, &journal[i])) {
                        let _ = slot.remove();
                    }
                }
                7 => missing_ok(stage.directory.unlink(&owned(i)))?,
                k @ 8..=10 => missing_ok(
                    stage
                        .directory
                        .unlink([JOURNAL_PENDING, "journal", OWNER][k as usize - 8]),
                )?,
                11 => return stage.remove(),
                _ => unreachable!(),
            }
        }
    }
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

fn decode(mut file: File) -> io::Result<Vec<Artifact>> {
    let mut data = Vec::new();
    file.read_to_end(&mut data)?;
    let mut rows = vec![0; data.len().max(5)];
    let mut dst = vec![0; data.len()];
    let mut scratch = vec![0; data.len()];
    loop {
        match cli_k::cli_publish_decode(&data, &mut rows, &mut dst, &mut scratch).unwrap() {
            -1 => rows.resize(rows.len() * 2, 0),
            -2 => {
                // Only for serde's typed diagnostic. Never publish a Rust answer.
                let e = serde_json::from_reader::<_, Vec<Artifact>>(data.as_slice())
                    .err()
                    .ok_or_else(|| io::Error::other("K rejected a valid publication journal"))?;
                return Err(e.into());
            }
            n => {
                return Ok(rows[..n as usize]
                    .chunks_exact(5)
                    .map(|row| {
                        let text = |i: usize| {
                            let start = row[i] as usize;
                            String::from_utf8(dst[start..start + row[i + 1] as usize].to_vec())
                                .unwrap()
                        };
                        Artifact {
                            path: text(1).into(),
                            had_file: row[0] & 1 != 0,
                            replace: row[0] & 2 != 0,
                            slot: (row[0] & 4 != 0).then(|| text(3)),
                        }
                    })
                    .collect());
            }
        }
    }
}

impl Transaction {
    fn rollback(
        &self,
        stage: &Slot,
        journal: &[Artifact],
        slots: &[Option<Slot>],
    ) -> io::Result<()> {
        let ready = identity(&stage.directory, "ready")?.is_some();
        let mut actions = vec![0; journal.len()];
        let mut parents = Vec::new();
        let mut state = [0; 2];
        loop {
            let next = cli_k::cli_publish_recovery(&mut state, &actions, ready).unwrap();
            let i = (next >> 32) as usize;
            match next as u32 {
                0 => return Ok(()),
                1 => {
                    let artifact = &journal[i];
                    let slot = slots[i].as_ref().ok_or_else(|| {
                        io::Error::other("publication recovery is missing a slot")
                    })?;
                    let (parent, name) = parent_and_name(&artifact.path)?;
                    let required = |name| {
                        identity(&slot.directory, name)?.ok_or_else(|| {
                            io::Error::other(format!(
                                "publication recovery is missing `{name}` in {}",
                                slot.path.display()
                            ))
                        })
                    };
                    let before = artifact.had_file.then(|| required("old")).transpose()?;
                    let after = artifact.replace.then(|| required("new")).transpose()?;
                    let current = identity(&parent, name)?;
                    let mut ids = [0; 9];
                    for (j, id) in [before, after, current].into_iter().enumerate() {
                        if let Some((dev, ino)) = id {
                            ids[j * 3..j * 3 + 3].copy_from_slice(&[1, dev, ino]);
                        }
                    }
                    actions[i] = cli_k::cli_publish_restore(flags(artifact), &ids).unwrap();
                    if actions[i] == 5 {
                        return Err(io::Error::other(format!(
                            "{} changed after publication started; restore the recorded output before retrying",
                            artifact.path.display()
                        )));
                    }
                    parents.push((parent, name));
                }
                2 => slots[i].as_ref().unwrap().restore(
                    &parents[i].0,
                    parents[i].1,
                    &journal[i].path,
                )?,
                3 => missing_ok(parents[i].0.unlink(parents[i].1))?,
                4 => {
                    return Err(io::Error::other(
                        "publication recovery is missing its journal",
                    ));
                }
                5 => return stage.directory.unlink("ready"),
                _ => unreachable!(),
            }
        }
    }
}
