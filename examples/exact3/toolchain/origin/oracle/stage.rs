use super::*;
use std::cell::RefCell;
thread_local! {
    static LOG:RefCell<(u8, Vec<u8>)>=const{RefCell::new((0,Vec::new()))};
}
struct File(u8);
fn observe(n: u8) -> std::io::Result<()> {
    LOG.with(|log| {
        let mut row = log.borrow_mut();
        row.1.push(n);
        if n == row.0 {
            Err(std::io::Error::other(format!("injected failure at {n}")))
        } else {
            Ok(())
        }
    })
}
impl File {
    fn lock(&self) -> std::io::Result<()> {
        observe(2)
    }
    fn sync_all(&self) -> std::io::Result<()> {
        observe(self.0)
    }
}
fn open_trust_subdir(dir: &File) -> Result<File> {
    assert_eq!(dir.0, 7);
    observe(1).map_err(io)?;
    Ok(File(6))
}
fn create_stage_file(fd: &File, bytes: &[u8]) -> Result<String> {
    assert_eq!(fd.0, 6);
    observe(bytes[0]).map_err(io)?;
    Ok(format!("stage-{}", bytes[0]))
}
struct PreparedOriginTrust {
    trust_fd: Option<File>,
    root_exists: bool,
    root_bytes: Vec<u8>,
    targets_bytes: Vec<u8>,
    timestamp_bytes: Option<Vec<u8>>,
    root_stage: Option<String>,
    targets_stage: Option<String>,
    timestamp_stage: Option<String>,
}
include!("reference_stage.rs");
include!("stage_driver.rs");

pub fn compare(flags: u8, fail: u8, emit: bool) -> bool {
    let run = |k: bool| {
        LOG.with(|log| *log.borrow_mut() = (fail, Vec::new()));
        let mut p = PreparedOriginTrust {
            trust_fd: (flags & 1 != 0).then_some(File(6)),
            root_exists: flags & 2 != 0,
            root_bytes: vec![3],
            targets_bytes: vec![4],
            timestamp_bytes: (flags & 4 != 0).then_some(vec![5]),
            root_stage: None,
            targets_stage: None,
            timestamp_stage: None,
        };
        let result = if k {
            xtc_stage(&mut p, &File(7))
        } else {
            p.stage_files(&File(7))
        };
        let trace = LOG.with(|log| std::mem::take(&mut log.borrow_mut().1));
        let held = u8::from(p.trust_fd.is_some())
            | (u8::from(p.root_stage.is_some()) << 1)
            | (u8::from(p.targets_stage.is_some()) << 2)
            | (u8::from(p.timestamp_stage.is_some()) << 3);
        (
            trace,
            held,
            err(result),
            p.root_stage,
            p.targets_stage,
            p.timestamp_stage,
        )
    };
    let expected = run(false);
    assert_eq!(run(true), expected);
    let tag = if expected.2.is_some() { fail } else { 0 };
    if emit {
        println!(
            "{}",
            json!(["stage", flags, fail, expected.0, expected.1, tag, expected.2])
        );
    }
    tag == 0
}
