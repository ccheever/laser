use super::*;
use exact_toolchain::trust_publish::{TARGETS_FILE, TIMESTAMP_FILE};
use std::cell::RefCell;
use std::fmt;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Errno(u8);
impl Errno {
    const NOENT: Self = Self(3);
}
impl fmt::Display for Errno {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "operation {}", self.0)
    }
}
struct OFlags;
impl OFlags {
    const RDONLY: u8 = 1;
    const DIRECTORY: u8 = 2;
    const CLOEXEC: u8 = 4;
}
struct AtFlags;
impl AtFlags {
    fn empty() -> u8 {
        0
    }
}
type Mode = AtFlags;
struct File;
struct Dir;
struct Name(Vec<u8>);
impl Name {
    fn file_name(&self) -> &Name {
        self
    }
    fn to_str(&self) -> std::result::Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(&self.0)
    }
    fn to_bytes(&self) -> &[u8] {
        &self.0
    }
}
#[derive(Default)]
struct Input {
    rows: std::collections::VecDeque<Vec<u8>>,
    ops: Vec<(u8, Vec<u8>)>,
    cut: usize,
    gone: bool,
}
thread_local! {static INPUT:RefCell<Input>=RefCell::new(Input::default());}
fn call(op: u8, name: &[u8]) -> std::result::Result<(), Errno> {
    INPUT.with(|input| {
        let mut s = input.borrow_mut();
        s.ops.push((op, name.to_owned()));
        if s.ops.len() == s.cut {
            if op == 4 && s.gone {
                Err(Errno::NOENT)
            } else {
                Err(Errno(op + 10))
            }
        } else {
            Ok(())
        }
    })
}
fn openat(_: &File, name: &str, flags: u8, _: u8) -> std::result::Result<File, Errno> {
    assert_eq!(name, ".");
    assert_eq!(flags, 7);
    call(1, &[])?;
    Ok(File)
}
fn unlinkat(_: &File, name: &str, _: u8) -> std::result::Result<(), Errno> {
    call(4, name.as_bytes())
}
impl File {
    fn sync_all(&self) -> std::result::Result<(), Errno> {
        call(5, &[])
    }
}
impl Dir {
    fn read_from(_: File) -> std::result::Result<Self, Errno> {
        call(6, &[])?;
        Ok(Dir)
    }
    fn next(&mut self) -> Option<std::result::Result<Name, Errno>> {
        let bytes = INPUT.with(|s| s.borrow_mut().rows.pop_front());
        if let Err(e) = call(2, bytes.as_deref().unwrap_or_default()) {
            return Some(Err(e));
        }
        bytes.map(|s| Ok(Name(s)))
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = call(3, &[]);
    }
}
include!("reference_scan.rs");
include!("scan_driver.rs");

fn compare(kind: u32, active: u64, rows: &[Vec<u8>], cut: usize, gone: bool, emit: bool) -> bool {
    let run = |k: bool| {
        INPUT.with(|s| {
            *s.borrow_mut() = Input {
                rows: rows.iter().cloned().collect(),
                cut,
                gone,
                ..Default::default()
            }
        });
        let result = if k {
            xtc_scan(&File, kind, active)
        } else {
            match kind {
                0 => list_origin_root_versions(&File).map(|v| (v, false)),
                1 | 2 => trust_dir_has_artifacts_inner(&File, kind == 2).map(|v| (vec![], v)),
                _ => cleanup_stale_stage_files(&File, active).map(|_| (vec![], false)),
            }
        };
        let ops = INPUT.with(|s| std::mem::take(&mut s.borrow_mut().ops));
        let (versions, found) = result.as_ref().cloned().unwrap_or_default();
        (ops, versions, kind != 3 && found, err(result.map(drop)))
    };
    let expected = run(false);
    let actual = run(true);
    assert_eq!(actual, expected, "kind {kind}, active {active}, cut {cut}");
    if emit {
        println!(
            "{}",
            json!(["scan", kind, active, rows, cut, gone, expected])
        );
    }
    expected.3.is_none()
}
pub fn fixed() {
    let v = vec![
        b"root.4.txt".to_vec(),
        b"root.09.txt".to_vec(),
        b"root.+1.txt".to_vec(),
        b"root.0.txt".to_vec(),
        b"root.1.txt".to_vec(),
        b"root.18446744073709551615.txt".to_vec(),
        b"root.18446744073709551616.txt".to_vec(),
        b"root.4.txt".to_vec(),
    ];
    let other = vec![
        b"ignore".to_vec(),
        b".trust-active.7.txt".to_vec(),
        b".trust-active.5.txt".to_vec(),
        b".trust-stage-s".to_vec(),
        b".trust-active.8.txt".to_vec(),
        b".trust-exposed-ts-old".to_vec(),
        b".trust-restore-x".to_vec(),
        b".trust-prev-targets.x".to_vec(),
        b".trust-ts-targets.y".to_vec(),
    ];
    let mut all = v.clone();
    all.extend(other.iter().cloned());
    all.extend([
        b"targets.txt".to_vec(),
        b"timestamp.txt".to_vec(),
        b".trust-stage-".to_vec(),
        b".trust-active.".to_vec(),
        b".trust-active.7.txt!".to_vec(),
        b".trust-stage-\xff".to_vec(),
        vec![0xff],
        b"root..txt".to_vec(),
        b"root.-1.txt".to_vec(),
        b"root.0001.txt".to_vec(),
        b"root.23.tar".to_vec(),
        b"root. 1.txt".to_vec(),
        b"root.1.txt\n".to_vec(),
        b"targets.tx".to_vec(),
        b"timestamps.txt".to_vec(),
    ]);
    for kind in 0..4 {
        compare(kind, 7, &[], 0, false, true);
        for name in &all {
            compare(kind, 7, std::slice::from_ref(name), 0, false, true);
        }
        for rows in [&v, &other] {
            for cut in 0..=rows.len() + 14 {
                compare(kind, 7, rows, cut, false, true);
                if kind == 3 {
                    compare(kind, 7, rows, cut, true, true);
                }
            }
        }
    }
}
pub fn limits() {
    for count in [4095, 4096, 4097] {
        compare(0, 7, &vec![b"root.1.txt".to_vec(); count], 0, false, false);
    }
    for count in [8191, 8192, 8193] {
        for kind in 0..4 {
            compare(kind, 7, &vec![b"ignore".to_vec(); count], 0, false, false);
        }
    }
    compare(3, 7, &vec![b"ignore".to_vec(); 8193], 8195, false, false);
    println!("16 scan limit comparisons");
}
pub fn random(next: &mut impl FnMut() -> u64) -> bool {
    let mut rows = vec![];
    for _ in 0..next() % 7 {
        let n = next();
        let name = match n % 15 {
            0 => format!("root.{n}.txt"),
            1 => format!("root.+{n}.txt"),
            2 => format!("root.0{n}.txt"),
            3 => format!(".trust-active.{}.txt", n % 13),
            4 => ".trust-prev-targets.".into(),
            5 => ".trust-stage-".into(),
            6 => "targets.txt".into(),
            7 => "timestamp.txt".into(),
            8 => ".trust-exposed-ts-".into(),
            9 => ".trust-ts-targets.".into(),
            10 => ".trust-restore-".into(),
            _ => format!("ignored-{n}"),
        };
        rows.push(name.into_bytes());
    }
    compare(
        (next() % 4) as u32,
        next() % 13,
        &rows,
        (next() % 14) as usize,
        next() % 2 == 0,
        false,
    )
}
