use crate::{io, refuse, validate_manifest, xtc, Files, Manifest, Refusal, Result};
use std::io::Read;

#[derive(Default)]
struct Job([u64; 9]);

impl Job {
    fn step(
        &mut self,
        name: &str,
        data: &[u8],
        pin: &str,
        values: [u64; 4],
        error: Option<Refusal>,
    ) -> Result<u32> {
        let reply = [
            self.0[1],
            u64::from(error.is_none()),
            values[0],
            values[1],
            values[2],
            values[3],
        ];
        let action = u32::from(self.0[1] != 0);
        let mut reason = [0; 64];
        let op = xtc::xtc_unpack_step(
            action,
            name.as_bytes(),
            data,
            pin.as_bytes(),
            &mut self.0,
            &reply,
            &mut reason,
        )
        .unwrap();
        assert_ne!(op, 255, "invalid unpack reply");
        if op != 0 {
            return Ok(op);
        }
        let message = std::str::from_utf8(&reason[..self.0[3] as usize]).unwrap();
        match self.0[2] {
            0 => Ok(0),
            1 => Err(refuse("toolchain.hash-mismatch", message)),
            2 => Err(refuse("toolchain.archive-truncated", message)),
            3 => Err(refuse("toolchain.unsafe-path", name)),
            4..=7 => Err(refuse("toolchain.manifest-mismatch", message)),
            8 => Err(refuse("toolchain.manifest-mismatch", name)),
            9 => Err(error.unwrap()),
            _ => panic!("bad unpack status"),
        }
    }

    fn child<T>(&mut self, result: Result<T>) -> Result<T> {
        match result {
            Ok(v) => Ok(v),
            Err(e) => {
                self.step("", &[], "", [0; 4], Some(e))?;
                unreachable!()
            }
        }
    }
    fn observed(&mut self, value: u64) -> Result<u32> {
        self.step("", &[], "", [value, 0, 0, 0], None)
    }
}

pub(crate) fn run(bytes: &[u8], expected: &str, target: &str) -> Result<(Manifest, Files)> {
    let mut job = Job::default();
    assert_eq!(job.step("", bytes, expected, [0; 4], None)?, 1);
    let raw = job.child(gunzip(bytes, job.0[8]))?;
    let mut op = job.step("", &raw, "", [0; 4], None)?;
    assert_eq!(op, 2);
    let mut tar = tar::Archive::new(&raw[..]);
    let mut entries = job.child(
        tar.entries()
            .map_err(|e| refuse("toolchain.archive-truncated", e)),
    )?;
    let mut entry = None;
    let mut name = String::new();
    let mut content = Vec::new();
    let mut files = Files::new();
    loop {
        op = match op {
            2 => {
                entry = job.child(
                    entries
                        .next()
                        .transpose()
                        .map_err(|e| refuse("toolchain.archive-truncated", e)),
                )?;
                if let Some(file) = entry.as_ref() {
                    name = job.child(
                        String::from_utf8(file.path_bytes().to_vec())
                            .map_err(|e| refuse("toolchain.unsafe-path", e)),
                    )?;
                    let kind = if file.header().entry_type().is_file() {
                        1
                    } else {
                        2
                    };
                    job.step(&name, &[], "", [kind, 0, 0, 0], None)?
                } else {
                    job.observed(0)?
                }
            }
            3 => {
                let mode = job.child(entry.as_ref().unwrap().header().mode().map_err(io))?;
                job.observed(u64::from(mode))?
            }
            4 => {
                job.child(entry.take().unwrap().read_to_end(&mut content).map_err(io))?;
                job.observed(0)?
            }
            5 => {
                let old = files.insert(
                    std::mem::take(&mut name),
                    (std::mem::take(&mut content), job.0[4] != 0),
                );
                job.observed(u64::from(old.is_some()))?
            }
            6 => break,
            _ => unreachable!(),
        };
    }
    let manifest = files.remove_entry("manifest.json");
    assert_eq!(job.observed(u64::from(manifest.is_some()))?, 7);
    let (key, (bytes, _)) = manifest.unwrap();
    let m: Manifest = job.child(
        serde_json::from_slice(&bytes).map_err(|e| refuse("toolchain.manifest-mismatch", e)),
    )?;
    job.child(validate_manifest(&m, target))?;
    assert_eq!(job.observed(m.files.len() as u64)?, 8);
    files.insert(key, (bytes, false));
    op = job.observed(0)?;
    let mut rows = m.files.iter();
    while op == 9 {
        let (k, file) = rows.next().unwrap();
        let actual = files.get(k);
        let (data, exec) = actual.map(|(b, x)| (b.as_slice(), *x)).unwrap_or_default();
        op = job.step(
            k,
            data,
            &file.sha256,
            [
                u64::from(actual.is_some()),
                file.bytes,
                u64::from(file.executable),
                u64::from(exec),
            ],
            None,
        )?;
    }
    assert_eq!(op, 0);
    Ok((m, files))
}

pub(crate) fn gunzip(bytes: &[u8], bound: u64) -> Result<Vec<u8>> {
    let mut job = [0; 3];
    let mut raw = Vec::new();
    loop {
        let tag = xtc::xtc_archive_gzip(bytes, bound, &mut job, &mut raw).unwrap();
        let reason = match tag {
            0 => {
                raw.truncate(job[1] as usize);
                return Ok(raw);
            }
            1 => "unexpected end of file",
            2 => "invalid gzip header",
            3 => "gzip header field too long",
            4 => "corrupt gzip stream does not have a matching checksum",
            5 => "incomplete deflate stream",
            6 => "corrupt deflate stream",
            7 => "expected a complete bounded tar archive",
            8 => {
                assert!(job[2] > raw.len() as u64 && job[2] < bound);
                raw.resize(job[2] as usize, 0);
                continue;
            }
            _ => panic!("invalid gzip loan"),
        };
        return Err(refuse("toolchain.archive-truncated", reason));
    }
}
