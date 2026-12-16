// The stock write_files body runs against deterministic handle facts.
// Every event records the operation, input handle, error class, result
// token or count, and the exact argument bytes. No NT API is invoked.
use super::{Refusal, Result};
use serde_json::json;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    io::{self as stdio, ErrorKind, Write},
    path::Path,
};
type Files = BTreeMap<String, (Vec<u8>, bool)>;
include!("winwrite_reference.rs");

#[derive(Default)]
struct Script {
    events: Vec<u8>,
    next: u8,
    effect: u8,
    fail: u8,
    error: u8,
    missing: bool,
    short: bool,
}
thread_local!(static SCRIPT:RefCell<Script>=RefCell::new(Script::default()));
fn event(op: u8, handle: u8, arg: &[u8]) -> stdio::Result<u8> {
    SCRIPT.with(|db| {
        let mut s = db.borrow_mut();
        let mut error = 0;
        if op != 8 {
            s.effect += 1;
            if s.effect == s.fail {
                error = s.error;
            } else if op == 4 && s.missing {
                error = 1;
            }
        }
        let result = if op == 8 || error != 0 {
            0
        } else if op == 7 {
            if s.short {
                arg.len().min(2) as u8
            } else {
                arg.len() as u8
            }
        } else {
            s.next += 1;
            s.next
        };
        if error == 4 {
            error = 0;
        }
        s.events
            .extend([op, handle, error, result, u8::try_from(arg.len()).unwrap()]);
        s.events.extend(arg);
        match error {
            0 => Ok(result),
            1 => Err(ErrorKind::NotFound.into()),
            2 => Err(ErrorKind::Interrupted.into()),
            _ => Err(ErrorKind::PermissionDenied.into()),
        }
    })
}
struct Handle(u8);
struct Directory(Handle);
fn open_root(_: &Path) -> stdio::Result<Directory> {
    event(1, 0, &[]).map(|h| Directory(Handle(h)))
}
impl Drop for Handle {
    fn drop(&mut self) {
        event(8, self.0, &[]).unwrap();
    }
}
impl Handle {
    fn try_clone(&self) -> stdio::Result<Self> {
        event(3, self.0, &[]).map(Handle)
    }
}
impl Directory {
    fn child(&self, name: &str, follow: bool) -> stdio::Result<Self> {
        assert!(!follow);
        event(4, self.0 .0, name.as_bytes()).map(|h| Directory(Handle(h)))
    }
    fn private_child(&self, name: &str) -> stdio::Result<Self> {
        event(5, self.0 .0, name.as_bytes()).map(|h| Directory(Handle(h)))
    }
    fn private_file(&self, name: &str) -> stdio::Result<Handle> {
        event(6, self.0 .0, name.as_bytes()).map(Handle)
    }
}
impl Write for Handle {
    fn write(&mut self, b: &[u8]) -> stdio::Result<usize> {
        event(7, self.0, b).map(usize::from)
    }
    fn flush(&mut self) -> stdio::Result<()> {
        unreachable!()
    }
}

fn compare(files: Files, fail: u8, error: u8, missing: bool, short: bool) {
    SCRIPT.with(|s| {
        *s.borrow_mut() = Script {
            fail,
            error,
            missing,
            short,
            ..Default::default()
        }
    });
    let stock = write_files(Path::new("cache"), files.clone());
    let tape = SCRIPT.with(|s| s.borrow().events.clone());
    let mut inputs = vec![];
    for (key, (content, _)) in &files {
        inputs.extend([key.len() as u8, content.len() as u8]);
        inputs.extend(key.as_bytes());
        inputs.extend(content);
    }
    let mut step = 0;
    // Include the three descriptor leases retained through close.
    let mut j = [0; 32];
    let mut r = [0; 3];
    let (mut name, mut data): (&[u8], &[u8]) = (&[], &[]);
    let mut cursor = 0;
    let mut it = files.iter().enumerate();
    let mut reason = String::new();
    loop {
        let op = crate::xtc::xtc_winwrite_step(
            step,
            files.len() as u64,
            name,
            data.len() as u64,
            &mut j,
            &r,
        )
        .unwrap();
        if op == 0 {
            break;
        }
        step = 1;
        r = [j[1], 0, 0];
        if op == 2 {
            let (idx, (k, (v, _))) = it.next().unwrap();
            assert_eq!(j[11], idx as u64);
            name = k.as_bytes();
            data = v;
            continue;
        }
        let row = &tape[cursor..];
        assert_eq!(
            (op, j[3]),
            (row[0] as u32, row[1] as u64),
            "fail={fail} error={error} trace={tape:?}"
        );
        let arg = match op {
            4..=6 => &name[j[6] as usize..(j[6] + j[7]) as usize],
            7 => &data[j[4] as usize..(j[4] + j[5]) as usize],
            _ => &[][..],
        };
        assert_eq!(arg, &row[5..5 + row[4] as usize]);
        cursor += 5 + row[4] as usize;
        r[1] = row[2] as u64;
        r[2] = row[3] as u64;
        if row[2] != 0 {
            let kind = match row[2] {
                1 => ErrorKind::NotFound,
                2 => ErrorKind::Interrupted,
                _ => ErrorKind::PermissionDenied,
            };
            reason = stdio::Error::from(kind).to_string();
        }
    }
    assert_eq!(cursor, tape.len());
    assert_eq!(&j[8..11], &[0, 0, 0]);
    let status = match stock {
        Ok(()) => 0,
        Err(e) => {
            assert_eq!(e.code, "toolchain.io");
            assert_eq!(e.remedy, None);
            if e.reason == "failed to write whole buffer" {
                2
            } else {
                assert_eq!(e.reason, reason);
                1
            }
        }
    };
    assert_eq!(j[2], status);
    println!("{}", json!(["winwrite", files.len(), inputs, tape, status]));
}

pub fn emit() {
    let files = Files::from([
        ("a/b/λ".into(), (b"12345".to_vec(), true)),
        ("z".into(), (vec![], false)),
    ]);
    compare(Files::new(), 0, 0, false, false);
    for missing in [false, true] {
        compare(files.clone(), 0, 0, missing, true);
        for fail in 1..=if missing { 10 } else { 8 } {
            compare(files.clone(), fail, 3, missing, false);
        }
    }
    for err in [2, 4] {
        compare(files.clone(), 6, err, false, true);
    }
    for name in ["", "x/", "a//b", "/file", "δ/a/b/γ"] {
        compare(
            Files::from([(name.to_owned(), (b"ab".to_vec(), false))]),
            0,
            0,
            true,
            false,
        );
    }
}
