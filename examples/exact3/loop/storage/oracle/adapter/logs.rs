use super::{storage_ffi::ffi::*, Command, Record};
use std::{
    ffi::OsStr,
    fs,
    io::{self, Read, Seek, SeekFrom, Write},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub(super) const LOG_LIMIT: usize = 8000;
fn log_name(kind: u32, stem: &str) -> String {
    let mut dst = vec![0; 64];
    loop {
        let n = lo_storage_log_name(kind, stem.as_bytes(), &mut dst).unwrap() as usize;
        assert!(n > 0);
        if n <= dst.len() {
            dst.truncate(n);
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(n, 0);
    }
}

pub(super) fn failure_log(log: &str, prefix: &str) -> String {
    let mut dst = vec![0; 32000];
    let n = lo_storage_failure_log(log.as_bytes(), prefix.as_bytes(), &mut dst).unwrap();
    assert!(n <= 32000);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

fn filename(row: &Command) -> String {
    let text = row.units.first().unwrap_or(&row.command);
    let mut dst = vec![0; text.len() + 32];
    loop {
        let n = lo_storage_filename(u32::from(!row.units.is_empty()), text.as_bytes(), &mut dst)
            .unwrap() as usize;
        assert!(n > 0);
        if n <= dst.len() {
            dst.truncate(n);
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(n, 0);
    }
}

fn drive(
    job: u32,
    input: &[u8],
    mut effect: impl FnMut(&[u64], &[u8], &mut [u64], &mut Vec<u8>) -> io::Result<()>,
) -> io::Result<Vec<u64>> {
    let mut s = vec![0u64; 64];
    let mut b = vec![0; 64];
    let mut pending = Vec::new();
    let mut reply = Vec::new();
    let mut action = 0;
    let mut errors = Vec::new();
    loop {
        let op = lo_storage_step(action, job, input, &mut s, &mut b, &reply).unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        let mut r = vec![s[1], 0, 0, s[2], s[3], 0];
        let range = s[7] as usize..(s[7] + s[8]) as usize;
        if op == 1 {
            s.resize(s.len().max(s[5] as usize), 0);
            b.resize(b.len().max(s[6] as usize), 0);
            b[s[9] as usize..(s[9] + s[10]) as usize].copy_from_slice(&pending);
            r[5] = s[10];
            pending.clear();
        } else {
            let arg = if matches!(s[4], 72 | 74) {
                &input[range]
            } else {
                &b[range]
            };
            if let Err(e) = effect(&s, arg, &mut r, &mut pending) {
                r[2] = match e.kind() {
                    io::ErrorKind::NotFound => 1,
                    io::ErrorKind::AlreadyExists => 9,
                    _ => 6,
                };
                errors.push((s[4], e));
            }
            if op == 7 && (r[2] == 0 || !pending.is_empty()) {
                r[2] = 8;
                r[5] = pending.len() as u64;
            }
        }
        reply = r;
    }
    if s[15] == 0 {
        return Ok(s);
    }
    let failure = s[15];
    if failure == 78 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            log_name(3, ""),
        ));
    }
    Err(errors
        .into_iter()
        .find(|(flag, _)| *flag == failure)
        .map(|(_, e)| e)
        .unwrap_or_else(|| io::Error::other(format!("storage protocol error {failure}"))))
}

#[derive(Clone, Debug, Default)]
pub(super) struct Capture {
    spool: Option<Arc<Mutex<fs::File>>>,
    row: [u64; 3],
    error: Option<String>,
}

pub(super) fn start_capture(commands: &mut [Command]) -> io::Result<()> {
    let mut file = None;
    drive(4, &0u64.to_le_bytes(), |s, _, _, _| {
        match s[4] {
            70 => file = Some(tempfile::tempfile()?),
            99 => {
                file.take();
            }
            _ => unreachable!(),
        }
        Ok(())
    })?;
    let spool = Arc::new(Mutex::new(file.unwrap()));
    for row in commands {
        row.capture.spool = Some(spool.clone());
    }
    Ok(())
}

fn write(file: &mut fs::File, output: &str, mode: u64) -> io::Result<(u64, u64)> {
    let mut input = mode.to_le_bytes().to_vec();
    let data = output.as_bytes();
    let mut plan = [0; 4];
    let mut notice = [0; 64];
    if lo_storage_segments(data.len() as u64, &[], &[], &mut plan, &mut notice).unwrap() == 1 {
        let first = &data[plan[0] as usize..][..plan[1] as usize];
        let last = &data[plan[2] as usize..][..plan[3] as usize];
        assert_eq!(
            lo_storage_segments(data.len() as u64, first, last, &mut plan, &mut notice).unwrap(),
            2
        );
    }
    input.extend(&data[..plan[0] as usize]);
    input.extend(&notice[..plan[1] as usize]);
    input.extend(&data[plan[2] as usize..]);
    let s = drive(4, &input, |s, arg, r, _| {
        match s[4] {
            71 => r[1] = file.seek(SeekFrom::End(0))?,
            72..=74 => file.write_all(arg)?,
            75 => r[1] = file.stream_position()?,
            _ => unreachable!(),
        }
        Ok(())
    })?;
    Ok((s[21], s[25]))
}
impl Capture {
    pub(super) fn save(&mut self, output: &str) {
        let spool = u32::from(self.spool.is_some());
        let mode = lo_storage_capture_row(0, spool, 0, 0, &mut self.row).unwrap();
        if mode == 0 {
            return;
        }
        let mut file = self.spool.as_ref().unwrap().lock().unwrap();
        let (action, start, end, error) = match write(&mut file, output, mode as u64) {
            Ok((a, b)) => (1, a, b, None),
            Err(e) => (2, 0, 0, Some(e.to_string())),
        };
        assert_eq!(
            lo_storage_capture_row(action, spool, start, end, &mut self.row).unwrap(),
            0
        );
        self.error = error;
    }
    fn copy(&self, dst: &mut fs::File, fallback: &str) -> io::Result<()> {
        let mut row = self.row;
        let spool = u32::from(self.spool.is_some());
        match lo_storage_capture_row(3, spool, 0, 0, &mut row).unwrap() {
            2 => {
                write(dst, fallback, 2)?;
            }
            4 => return Err(io::Error::other(self.error.clone().unwrap())),
            3 => {
                let mut f = self.spool.as_ref().unwrap().lock().unwrap();
                let input: Vec<_> = [3u64, row[1], row[2]]
                    .into_iter()
                    .flat_map(u64::to_le_bytes)
                    .collect();
                drive(4, &input, |s, _, r, _| {
                    match s[4] {
                        76 => {
                            f.seek(SeekFrom::Start(s[5]))?;
                        }
                        77 => r[5] = io::copy(&mut (&mut *f).take(s[6]), dst)?,
                        _ => unreachable!(),
                    }
                    Ok(())
                })?;
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}

fn retain(dir: &Path, input: &[u8]) -> io::Result<()> {
    let mut entries = None;
    let mut current = None;
    drive(6, input, |s, arg, r, pending| {
        let name = OsStr::from_bytes(arg);
        match s[4] {
            120 => r[1] = fs::symlink_metadata(dir)?.is_dir() as u64,
            121 => r[1] = fs::symlink_metadata(dir.join(log_name(0, "")))?.is_file() as u64,
            122 | 127 => {
                if entries.is_none() {
                    entries = Some(fs::read_dir(dir)?);
                }
                current = entries.as_mut().unwrap().next().transpose()?;
                if let Some(entry) = &current {
                    pending.extend(entry.file_name().as_bytes());
                    pending.push(0);
                }
            }
            123 | 128 => r[1] = current.as_ref().unwrap().file_type()?.is_file() as u64,
            124 => fs::remove_file(dir.join(name))?,
            125 => fs::remove_file(dir.join(log_name(0, "")))?,
            126 => fs::remove_dir(dir)?,
            129 => {
                let t = current.as_ref().unwrap().metadata()?.modified()?;
                let (before, d) = match t.duration_since(std::time::UNIX_EPOCH) {
                    Ok(d) => (false, d),
                    Err(e) => (true, e.duration()),
                };
                assert_eq!(
                    lo_storage_time(before, d.as_secs(), d.subsec_nanos(), r).unwrap(),
                    0
                );
            }
            130 => retain(&dir.join(name), &2u64.to_le_bytes())?,
            _ => unreachable!(),
        }
        Ok(())
    })?;
    Ok(())
}

pub(super) fn publish(directory: &Path, record: &mut Record) -> Result<PathBuf, String> {
    let stem = record.subset.as_ref().map_or_else(
        || record.revision.clone(),
        |sub| sub.record_stem(&record.revision),
    );
    let path = directory.join(log_name(2, &stem));
    let files = directory.join(&stem);
    let mut input = u64::from(record.subset.is_some()).to_le_bytes().to_vec();
    for cmd in &record.commands {
        input.extend(cmd.status.as_bytes());
        input.push(0);
    }
    let mut lock = None;
    let mut temp = None;
    let mut json_error = None;
    let mut name = String::new();
    drive(5, &input, |s, _, r, _| {
        let index = (s[22] as usize).wrapping_sub(1);
        match s[4] {
            1000 => fs::create_dir_all(directory)?,
            101 => {
                lock = Some(
                    fs::OpenOptions::new()
                        .write(true)
                        .create(true)
                        .truncate(false)
                        .open(directory.join(log_name(1, "")))?,
                )
            }
            102 => lock.as_ref().unwrap().lock()?,
            103 => fs::create_dir(&files)?,
            104 => {
                fs::File::create(files.join(log_name(0, "")))?;
            }
            105 => r[1] = fs::symlink_metadata(&files)?.is_dir() as u64,
            106 => r[1] = fs::symlink_metadata(files.join(log_name(0, "")))?.is_file() as u64,
            107 => {
                name = filename(&record.commands[index]);
                temp = Some(tempfile::NamedTempFile::new_in(&files)?);
            }
            108 => {
                let cmd = &record.commands[index];
                cmd.capture.copy(
                    temp.as_mut().unwrap().as_file_mut(),
                    cmd.log_tail.as_deref().unwrap_or_default(),
                )?;
            }
            109 => {
                if let Err(e) = temp.take().unwrap().persist(files.join(&name)) {
                    temp = Some(e.file);
                    return Err(e.error);
                }
            }
            110 => record.commands[index].log_file = Some(Path::new(&stem).join(&name)),
            111 => {
                for cmd in &mut record.commands {
                    cmd.capture = Capture::default();
                }
            }
            112 => {
                if let Err(e) = crate::write_json(&path, record) {
                    json_error = Some(e);
                    return Err(io::Error::other("write_json"));
                }
            }
            113 => {
                let mut keep = 2u64.to_le_bytes().to_vec();
                for cmd in &record.commands {
                    if let Some(file) = cmd.log_file.as_ref().and_then(|p| p.file_name()) {
                        keep.extend(file.as_bytes());
                        keep.push(0);
                    }
                }
                retain(&files, &keep)?;
            }
            114 => {
                let mut current = 3u64.to_le_bytes().to_vec();
                current.extend(path.file_name().unwrap().as_bytes());
                retain(directory, &current)?;
            }
            99 => {
                if s[2] == 2 {
                    temp.take();
                } else {
                    lock.take();
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    })
    .map_err(|e| {
        json_error.unwrap_or_else(|| {
            super::storage::message(
                &[0; 64],
                80,
                0,
                &directory.display().to_string(),
                "",
                &e.to_string(),
            )
        })
    })?;
    Ok(path)
}
