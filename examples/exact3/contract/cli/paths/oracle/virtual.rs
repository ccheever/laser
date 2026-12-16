#![allow(dead_code)]
// The scores below are not an oracle. They are scripted Directory responses
// supplied identically to pinned Rust and the K adapter.
use std::{cell::RefCell, io, path::Path};
#[cfg(sweep)]
mod virtual_k;
mod virtual_ref;
mod virtual_sources;
#[cfg(sweep)]
extern crate self as cli_k;
#[cfg(sweep)]
#[path = "abi/read.rs"]
mod read;
#[cfg(sweep)]
#[path = "abi/walk.rs"]
mod walk;
#[cfg(sweep)]
#[path = "abi/workspace_policy.rs"]
mod workspace;
#[cfg(sweep)]
use read::{cli_policy_limits, cli_workspace_read};
#[cfg(sweep)]
use walk::cli_walk_contract_dir;
#[cfg(sweep)]
use workspace::{cli_policy_path, cli_workspace_policy_scrub_message};

#[derive(Debug, Default)]
struct Fixture {
    data: Vec<u8>,
    names: Vec<String>,
    ops: Vec<(u8, String, usize)>,
    fault: u8,
}
thread_local! {static HOST:RefCell<Fixture>=RefCell::default();}
struct Directory(usize);
struct Kind {
    regular: bool,
    directory: bool,
}
fn record(code: u8, name: &str, cap: usize) -> io::Result<()> {
    HOST.with_borrow_mut(|h| {
        h.ops.push((code, name.to_owned(), cap));
        if h.fault == code {
            return Err(io::Error::other("refused"));
        }
        if name == "gone" {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(())
    })
}
impl Directory {
    fn root(s: &str, _: bool) -> io::Result<Self> {
        record(3, s, 0)?;
        Ok(Self(0))
    }
    fn child(&self, s: &str, _: bool) -> io::Result<Self> {
        record(4, s, 0)?;
        Ok(Self(self.0 + 1))
    }
    fn kind(&self, s: &str) -> io::Result<Kind> {
        record(5, s, 0)?;
        Ok(Kind {
            regular: s != "dir" && s != "link",
            directory: s == "dir",
        })
    }
    fn read(&self, s: &str) -> io::Result<Vec<u8>> {
        record(6, s, 0)?;
        Ok(HOST.with_borrow(|h| h.data.clone()))
    }
    fn read_bounded(&self, s: &str, cap: usize) -> io::Result<Vec<u8>> {
        record(7, s, cap)?;
        HOST.with_borrow(|h| {
            if h.data.len() > cap {
                Err(io::Error::other(format!(
                    "file `{s}` exceeds {cap}-byte read limit"
                )))
            } else {
                Ok(h.data.clone())
            }
        })
    }
    fn names_bounded(&self, limit: usize) -> io::Result<(Vec<String>, bool)> {
        record(8, "", limit)?;
        HOST.with_borrow(|h| {
            let mut names = if self.0 == 0 {
                h.names.clone()
            } else {
                vec!["inner.contract".to_owned(), "x.contract".to_owned()]
            };
            let truncated = names.len() > limit;
            names.truncate(limit);
            names.sort();
            Ok((names, truncated))
        })
    }
}
fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_owned();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn take() -> Vec<(u8, String, usize)> {
    HOST.with_borrow_mut(|h| std::mem::take(&mut h.ops))
}
fn observed<T>(result: io::Result<T>) -> Result<T, (io::ErrorKind, String)> {
    result.map_err(|e| (e.kind(), e.to_string()))
}
fn setup(data: Vec<u8>, names: Vec<String>, fault: u8) {
    HOST.with_borrow_mut(|h| {
        h.data = data;
        h.names = names;
        h.fault = fault;
        h.ops.clear();
    });
}

#[cfg(not(sweep))]
fn main() {
    let p = virtual_ref::fixture("/w");
    for raw in [
        "x", "a/b", "gone/b", "gone", "dir", "link", "", "..", "a/../b", "./x", "a\\b", "/other",
        "/w/y",
    ] {
        for fault in [0, 3, 4, 5, 7] {
            for mode in [1, 2] {
                setup(b"hello".to_vec(), vec![], fault);
                let result = if mode == 1 {
                    p.resolve_relative_path(raw)
                } else {
                    p.read_relative_file(raw, 5).map(|(a, b, _)| (a, b))
                };
                let (code, body, rel) = match result {
                    Ok((a, b)) => (10, a.to_str().unwrap().to_string(), b),
                    Err(e) if e.to_string() == "refused" || e.kind() == io::ErrorKind::NotFound => {
                        (11, e.to_string(), String::new())
                    }
                    Err(e) => (12, e.to_string(), String::new()),
                };
                print!(
                    "read\t{mode}\t{}\t{fault}\t{code}\t{}\t{}",
                    hex(raw.as_bytes()),
                    hex(body.as_bytes()),
                    hex(rel.as_bytes())
                );
                for (op, name, cap) in take() {
                    print!("\t{op}:{}:{cap}", hex(name.as_bytes()));
                }
                println!();
            }
        }
    }
    for names in [
        vec![],
        vec!["a.contract", "b", "z.contract"],
        vec![
            "dir",
            "gone",
            "link",
            "a.contract",
            "dir.contract",
            ".git",
            "target",
            "node_modules",
            "q.contract",
        ],
    ] {
        for (limit, depth, entries) in [
            (0, 2, 12),
            (1, 2, 12),
            (8, 0, 12),
            (8, 2, 12),
            (8, 2, 2),
            (8, 2, 0),
            (8, 2, 3),
        ] {
            for fault in [0, 4, 5, 8] {
                setup(vec![], names.iter().map(|s| s.to_string()).collect(), fault);
                let result = p.list_contract_files(None, limit, depth, entries);
                let (code, files, trunc) = match result {
                    Ok((_, files, trunc)) => (6, files, trunc),
                    Err(_) => (7, vec![], false),
                };
                let mut packed = vec![];
                for f in files {
                    packed.push(f.len() as u8);
                    packed.extend(f.as_bytes());
                }
                println!(
                    "walk\t{limit}\t{depth}\t{entries}\t{fault}\t{code}\t{}\t{}\t{}",
                    names.len(),
                    hex(&packed),
                    u8::from(trunc)
                );
            }
        }
    }
}

#[cfg(sweep)]
fn main() {
    use virtual_k as k;
    use virtual_ref as r;
    let a = r::fixture("/w");
    let b = k::fixture("/w");
    let root = Path::new("/w");
    let mut seed = 0x5ca1ab1eu64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let mut total = 0;
    let mut truncated = 0;
    let mut refused = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let mut data = "aβ\r\n\0".repeat(next(6)).into_bytes();
        data.insert(next(data.len() + 1), i as u8);
        if i % 5000 == 0 {
            data.resize(16383 + next(3), b'x');
        }
        if std::str::from_utf8(&data).is_err() {
            invalid += 1;
        }
        let mut names = Vec::new();
        let alphabet = [
            ".git",
            "target",
            "node_modules",
            "gone",
            "dir",
            "link",
            "x",
            "y.contract",
            "a.contract",
            "z.contract",
            ".contract",
            "dir.contract",
            "q\n.contract",
            "🙂.contract",
            "xx.contracts",
        ];
        for _ in 0..next(14) {
            let mut name = alphabet[next(alphabet.len())].to_owned();
            if next(3) == 0 {
                name = format!("{}{}", next(512), name);
            }
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let fault = [0, 0, 0, 0, 0, 3, 4, 5, 6, 7, 8][next(11)];
        setup(data, names, fault);
        let limit = next(12);
        let depth = next(3);
        let entries = next(20);
        let left = observed(a.list_contract_files(None, limit, depth, entries));
        let steps = take();
        let right = observed(b.list_contract_files(None, limit, depth, entries));
        assert_eq!(left, right, "list {i} {limit} {depth} {entries} {steps:?}");
        assert_eq!(steps, take(), "walk trace {i}");
        if left.as_ref().is_ok_and(|v| v.2) {
            truncated += 1;
        }
        let mut s = String::new();
        for _ in 0..next(5) {
            s += [
                "a/", "./", "../", "gone/", "dir/", "//", "/w/", "β/", "a\\b/",
            ][next(9)];
        }
        s += ["x", "gone", "dir", "link", "..", ".", "x.contract", ""][next(8)];
        let cap = [0, 4, 5, 13, 16384, usize::MAX][next(6)];
        let left = observed(a.read_relative_file(&s, cap));
        let steps = take();
        let right = observed(b.read_relative_file(&s, cap));
        assert_eq!(left, right, "read {i} {s:?} {cap} {steps:?}");
        assert_eq!(steps, take(), "read trace {i} {s:?}");
        if left.is_err() {
            refused += 1;
        }
        let left = observed(a.resolve_relative_path(&s));
        let steps = take();
        let right = observed(b.resolve_relative_path(&s));
        assert_eq!(left, right, "resolve {i} {s:?}");
        assert_eq!(steps, take(), "resolve trace {i} {s:?}");
        let mut x = r::ActivePolicy::from_policy(&a);
        let mut y = k::ActivePolicy::from_policy(&b);
        x.max_total_read_bytes = next(40);
        y.max_total_read_bytes = x.max_total_read_bytes;
        x.total_read_bytes = next(25);
        y.total_read_bytes = x.total_read_bytes;
        let key = root.join(&s);
        let pinned = next(2) == 0;
        let left = observed(r::read_bounded_under(Some(&mut x), root, &key, pinned));
        let steps = take();
        let right = observed(k::read_bounded_under(Some(&mut y), root, &key, pinned));
        assert_eq!(left, right, "bounded {i} {key:?}");
        assert_eq!(steps, take(), "bounded trace {i} {key:?}");
        assert_eq!(x.total_read_bytes, y.total_read_bytes, "charge {i}");
        total += 1;
    }
    println!(
        "seed 5ca1ab1e read_walk {total} errors {refused} truncated {truncated} invalid {invalid}"
    );
}

// In the scripted host only, supply the same Directory completions as
// the reference. The live comparison uses the K descriptor stack.
struct DirectoryWalk(Vec<(Directory, Vec<String>)>);
impl DirectoryWalk {
    fn from_open(root: Directory) -> Self {
        Self(vec![(root, Vec::new())])
    }
    fn step(&mut self, code: i32, limit: u64, index: u64, name: &mut String) -> io::Result<u32> {
        let (dir, names) = self.0.last_mut().unwrap();
        match code {
            1 => {
                let (batch, cut) = dir.names_bounded(limit as usize)?;
                *names = batch;
                Ok(if cut { 2 } else { 0 })
            }
            2 => match names.get(index as usize) {
                Some(s) => {
                    name.clone_from(s);
                    Ok(0)
                }
                None => Ok(1),
            },
            3 => Ok(match dir.kind(name)? {
                k if k.regular => 2,
                k if k.directory => 3,
                _ => 1,
            }),
            4 => {
                let child = dir.child(name, false)?;
                self.0.push((child, Vec::new()));
                Ok(0)
            }
            5 => {
                self.0.pop();
                Ok(0)
            }
            _ => unreachable!(),
        }
    }
}
