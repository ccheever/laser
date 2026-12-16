// Supply the pinned entered and identity bodies with opaque handles.
// The slash-root fixtures share component boundaries on both platforms.
use super::{Refusal, Result};
use serde_json::json;
use std::{cell::RefCell, io::ErrorKind::NotFound, path::Path};

#[derive(Default)]
struct Host {
    fail: usize,
    error: u8,
    calls: usize,
    next: u8,
    tape: Vec<u8>,
}
thread_local!(static HOST: RefCell<Host> = RefCell::new(Host::default()));
struct Directory(u8);

fn effect(op: u8, held: u8, name: &[u8]) -> std::io::Result<u8> {
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        h.calls += 1;
        let err = if op != 4 && h.calls == h.fail {
            h.error
        } else {
            0
        };
        let result = if err == 0 && matches!(op, 1 | 3) {
            h.next += 1;
            h.next
        } else {
            0
        };
        h.tape.extend([op, held, err, result, name.len() as u8]);
        h.tape.extend_from_slice(name);
        match err {
            0 => Ok(result),
            1 => Err(NotFound.into()),
            _ => Err(std::io::Error::other("denied")),
        }
    })
}
impl Drop for Directory {
    fn drop(&mut self) {
        effect(4, self.0, &[]).unwrap();
    }
}
impl Directory {
    fn child(&self, leaf: &str, create: bool) -> std::io::Result<Self> {
        assert!(!create);
        effect(3, self.0, leaf.as_bytes()).map(Self)
    }
}
fn root(p: &Path) -> std::io::Result<Directory> {
    effect(1, 0, p.as_os_str().as_encoded_bytes()).map(Directory)
}
mod exact_filesystem {
    pub fn identity(file: &u8) -> std::io::Result<(u64, u64)> {
        super::effect(2, *file, &[])?;
        Ok((77, 20 + u64::from(*file)))
    }
}
include!("winpath_reference.rs");

pub fn emit() {
    for path in ["/", "/a", "/a/b/c", "/a//./b/", "/λ/δ", "/a/../b"] {
        for single in [false, true] {
            let mut effects = 0;
            for fail in 0..=14 {
                if fail > effects {
                    break;
                }
                for error in 1..=2 {
                    if fail == 0 && error == 2 {
                        continue;
                    }
                    HOST.with(|h| {
                        *h.borrow_mut() = Host {
                            fail,
                            error,
                            ..Default::default()
                        }
                    });
                    let result = if single {
                        identity(Path::new(path)).map(|v| v.into_iter().collect())
                    } else {
                        entered(Path::new(path))
                    };
                    let host = HOST.with(|h| h.take());
                    if fail == 0 {
                        effects = host.calls;
                    }
                    let (status, ids) = match result {
                        Ok(ids) => (0, ids),
                        Err(e) => {
                            assert_eq!(e.code, "toolchain.io");
                            let tag = if e.reason == "invalid directory name" {
                                2
                            } else {
                                1
                            };
                            (tag, vec![])
                        }
                    };
                    println!(
                        "{}",
                        json!(["winpath", single, path, host.tape, status, ids])
                    );
                }
            }
        }
    }
}
