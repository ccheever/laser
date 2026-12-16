use super::model::{Outcome, Reason, Written};
use super::replace::{self, Failure};
use crate::bridge::library as k;
use crate::parse::Reader;
use exact_diag::{ids, FileEdit};
use std::{fs, io, path::Path};

#[path = "edit.rs"]
mod encoded;
use encoded::encode;

fn kind(t: fs::FileType) -> u32 {
    #[cfg(unix)]
    use std::os::unix::fs::FileTypeExt;
    if t.is_file() {
        return 0;
    }
    if t.is_dir() {
        return 1;
    }
    if t.is_symlink() {
        return 2;
    }
    #[cfg(unix)]
    {
        if t.is_fifo() {
            return 3;
        }
        if t.is_socket() {
            return 4;
        }
        if t.is_block_device() {
            return 5;
        }
        if t.is_char_device() {
            return 6;
        }
    }
    7
}

pub fn io_detail(error: &io::Error) -> String {
    let description = error.kind().to_string();
    let mut dst = vec![0; 128 + description.len()];
    let n = k::xcli_fix_io(
        error.kind() == io::ErrorKind::NotFound,
        description.as_bytes(),
        &mut dst,
    )
    .unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}

pub(super) struct Results {
    pub(super) state: k::XcliFixResults,
    table: Vec<u32>,
    data: Vec<u8>,
}

impl Results {
    pub(super) fn new(groups: usize) -> Self {
        Self {
            state: k::xcli_outcome_open().unwrap(),
            table: vec![0; groups * 6],
            data: Vec::new(),
        }
    }

    fn save(&mut self, state:&[u64], bytes:&[u8]) {
        self.data.resize(self.data.len()+state[1] as usize,0);
        assert!(k::xcli_outcome_save(&mut self.state,state,bytes,&mut self.table,&mut self.data).unwrap());
    }

    pub(super) fn read(&self, row:k::XcliFixItem, tail:&[u8]) -> Outcome {
        let result=k::xcli_outcome_get(self.state,&self.table,row,tail).unwrap();
        let data=if result.id==4 { tail } else { &self.data[..] };
        let start=result.start as usize;
        let value=String::from_utf8(data[start..start+result.size as usize].to_vec()).unwrap();
        match result.tag {
            0 | 1 => {
                let bytes=u64::from(result.low) | (u64::from(result.high)<<32);
                let w=Written {revision:value,bytes};
                if result.tag==0 { Outcome::Applied(w) } else { Outcome::WouldApply(w) }
            }
            2 | 3 => {
                let id=match result.id {
                    1 => ids::FIX_IO_FAILED,
                    2 => ids::FIX_STALE_REVISION,
                    3 => ids::FIX_EDIT_INVALID,
                    4 => ids::FIX_NOT_MACHINE_APPLICABLE,
                    _ => unreachable!(),
                };
                let r=Reason {id,detail:value};
                if result.tag==2 { Outcome::Skipped(r) } else { Outcome::Failed(r) }
            }
            _ => unreachable!(),
        }
    }
}

pub fn decide(path: &Path, edits: &[&FileEdit], dry_run: bool) -> Outcome {
    let mut files=Results::new(1);
    decide_into(path,edits,dry_run,&mut files);
    files.read(k::XcliFixItem {ask:0,group:1,detail:0},&[])
}

pub(super) fn decide_into(path: &Path, edits: &[&FileEdit], dry_run: bool, files:&mut Results) {
    let input = encode(edits);
    let mut t = vec![0; 128];
    let mut pool = vec![0; 256];
    let mut plan = vec![0; 256];
    let mut dst = vec![0; 256];
    let mut bytes = vec![];
    let mut state = [0; 6];
    let (mut status, mut description) = (0, String::new());
    let (mut ty, mut links, mut meta) = (0, 0, None);
    loop {
        let op = k::xcli_fix_file(
            &input,
            &bytes,
            description.as_bytes(),
            dry_run,
            cfg!(unix),
            ty,
            links,
            status,
            &mut state,
            &mut t,
            &mut pool,
            &mut plan,
            &mut dst,
        )
        .unwrap();
        if op == -1 {
            t.resize(t.len() * 2, 0);
            pool.resize(pool.len() * 2, 0);
            plan.resize(plan.len() * 2, 0);
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        status = 0;
        description.clear();
        let reply = match op {
            0 => return files.save(&state,&dst),
            1 => fs::symlink_metadata(path)
                .map(|m| {
                    ty = kind(m.file_type());
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        links = m.nlink();
                    }
                    meta = Some(m);
                })
                .map_err(Failure::Io),
            2 => fs::read(path)
                .map(|contents| bytes = contents)
                .map_err(Failure::Io),
            3 | 4 => {
                assert_eq!(plan[0], b'P');
                let mut r = Reader(&plan[1..state[4] as usize]);
                let _name = r.text();
                let before = r.text();
                let _after = r.text();
                let n = r.num();
                let contents = r.take(n);
                assert!(r.0.is_empty());
                let finish = match op {
                    3 => replace::rename,
                    4 => replace::rehearse,
                    _ => unreachable!(),
                };
                replace::replace(path, meta.as_ref().unwrap(), &before, contents, finish)
            }
            _ => unreachable!("unknown file request {op}"),
        };
        match reply {
            Ok(()) => {}
            Err(Failure::Stale(now)) => {
                status = 3;
                description = now
            }
            Err(Failure::Io(e)) => {
                status = match e.kind() {
                    io::ErrorKind::NotFound => 1,
                    _ => 2,
                };
                description = e.kind().to_string();
            }
        }
    }
}
