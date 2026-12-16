use super::volume::{Contents, Volume};
use super::*;
use std::os::unix::ffi::OsStrExt;

// The ABI record and byte loan are opaque between calls. Only K changes
// the occupied range, membership, outstanding lengths and observations.
#[derive(Default)]
pub(crate) struct Unlinked {
    journal: fh_k::NameJournal,
    bytes: Vec<u8>,
}

impl Volume {
    pub(super) fn retire(&mut self, n: u32, path: &Path) -> io::Result<()> {
        let entry = self.files.get(&n);
        let (kind, allocated, physical) = match entry.map(|e| &e.contents) {
            None => (0, 0, 0),
            Some(Contents::Log(l)) => (3, l.allocated, l.physical),
            Some(_) => (1 + u32::from(entry.unwrap().length.is_some()), 0, 0),
        };
        let mut job = fh_k::NameJob {
            kind,
            length: entry.and_then(|e| e.length).unwrap_or_default(),
            ..Default::default()
        };
        let mut answer = 0;
        loop {
            let u = &mut self.unlinked;
            let op = fh_k::retirement_step(
                &mut u.journal, &mut job, &mut u.bytes, path.as_os_str().as_bytes(), answer,
            ).unwrap();
            answer = match op {
                0 => return Ok(()),
                1 => { u.bytes.resize(job.required as usize, 0); 0 }
                5 => {
                    names::tally(path, names::Op::Length);
                    fs::metadata(path)?.len()
                }
                9 => { exact_store_files::NativeNames::unlink(&mut self.names, &path.to_owned())?; 0 }
                22 => { self.retirement_sync()?; 0 }
                40 => crate::fh_calls::fh_retired_log(allocated, physical),
                41 => u64::from(crate::fh_calls::fh_retire(
                    u.journal.count.into(), job.held, job.length,
                    self.seeded_with("FifthUnlinked"), self.seeded_with("UnlinkSynced"),
                )),
                42 => return Err(io::ErrorKind::NotFound.into()),
                _ => unreachable!("invalid name request {op}"),
            };
        }
    }

    fn retirement_sync(&mut self) -> io::Result<()> {
        self.names.arm();
        let dir = self.dir.clone();
        self.opening("a directory to sync", |n| n.directory(&dir))
    }

    fn retirement_request(&mut self, event: u32) -> io::Result<()> {
        let seeded = self.seeded_with("IdleKeepsUnlinked");
        match fh_k::retirement_event(&mut self.unlinked.journal, event, &[], &[], false, seeded).unwrap() {
            0 => Ok(()),
            22 => {
                self.retirement_sync()?;
                self.carried(&self.dir.clone(), true);
                Ok(())
            }
            op => unreachable!("invalid directory request {op}"),
        }
    }

    pub(super) fn carry_unlinked(&mut self) -> io::Result<()> { self.retirement_request(0) }
    pub(super) fn idle_unlinked(&mut self) -> io::Result<()> { self.retirement_request(1) }
    pub(super) fn rest_unlinked(&mut self) -> io::Result<()> { self.retirement_request(2) }
    pub(super) fn swept_sync(&mut self) { self.retirement_request(3).unwrap() }

    pub(super) fn carried(&mut self, dir: &Path, own: bool) {
        fh_k::retirement_event(
            &mut self.unlinked.journal, 4, self.dir.as_os_str().as_bytes(),
            dir.as_os_str().as_bytes(), own, false,
        ).unwrap();
    }

    pub(super) fn unlinked_bytes(&self) -> u64 {
        fh_k::retirement_event(
            &mut self.unlinked.journal.clone(), 5, &[], &[], false,
            self.seeded("HeldWithoutUnlinked"),
        ).unwrap()
    }

    #[cfg(any(test, feature = "observe"))]
    pub(super) fn retired(&self) -> (crate::Retired, Vec<(String, u64)>) {
        let s = &self.unlinked.journal;
        let counts = crate::Retired {
            unlinked: s.unlinked, carried: s.carried, synced: s.synced, syncs: s.syncs, idles: s.idles,
        };
        let rows = (0..s.count).map(|index| {
            let r = fh_k::retirement_at(s, index, &self.unlinked.bytes).unwrap();
            let bytes = &self.unlinked.bytes[r.start as usize..r.end as usize];
            (String::from_utf8_lossy(bytes).into_owned(), r.length)
        });
        (counts, rows.collect())
    }
}
