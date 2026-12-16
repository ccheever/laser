// The library is still stock at this stage. Drive the same real handles
// and directory batches via the generated K API, without a Rust name stack.
use exact_filesystem::Directory;
use std::fs;

#[allow(dead_code)]
mod host;
use host::ffi;

struct Walk {
    state: ffi::FsDirectoryWalk,
    frames: [ffi::Directory; 3],
    bytes: Vec<u8>,
}

impl Walk {
    fn call(&mut self, op: u32, name: &str, limit: u64) -> u32 {
        let w = &mut self.state;
        assert!(ffi::fs_directory_begin(w, &mut self.frames, op, limit).unwrap());
        let ticket = w.ticket;
        let q = if w.pending == 3 {
            // SAFETY: the top row owns the descriptor until this close.
            assert_eq!(unsafe { libc::close(w.fd as i32) }, 0);
            ffi::FsIo::default()
        } else {
            let mut work = self.bytes.split_off(w.base as usize);
            let mut session = ffi::FsSession::default();
            let q = host::run(
                &mut work,
                |log, b| {
                    ffi::fs_api(
                        &mut session,
                        w.pending,
                        w.fd,
                        w.arg,
                        w.limit,
                        name.as_bytes(),
                        &[],
                        &[],
                        &[],
                        log,
                        b,
                        std::process::id(),
                        cfg!(target_os = "macos"),
                    )
                },
                &mut |_, _| unreachable!(),
            );
            self.bytes.append(&mut work);
            q
        };
        assert_eq!(q.op, 0);
        assert!(
            ffi::fs_directory_complete(
                w,
                &mut self.frames,
                &self.bytes,
                ticket,
                q.err,
                q.fd,
                q.a,
                q.b,
                q.c,
                q.detail
            )
            .unwrap()
        );
        w.status
    }

    fn result(&self) -> &[u8] {
        &self.bytes[self.state.at as usize..][..self.state.size as usize]
    }

    fn check_batch(&mut self, expected: &[String]) {
        for (i, name) in expected.iter().enumerate() {
            assert!(
                ffi::fs_directory_name(&mut self.state, &mut self.frames, &self.bytes, i as u64)
                    .unwrap()
            );
            assert_eq!(self.state.status, 0);
            assert_eq!(self.result(), name.as_bytes());
        }
        assert!(
            ffi::fs_directory_name(
                &mut self.state,
                &mut self.frames,
                &self.bytes,
                expected.len() as u64
            )
            .unwrap()
        );
        assert_eq!(self.state.status, 1);
    }

    fn compare(&mut self, dir: &Directory, cap: usize) {
        let (names, truncated) = dir.names_bounded(cap).unwrap();
        assert_eq!(self.call(6, "", cap as u64), if truncated { 2 } else { 0 });
        self.check_batch(&names);
    }
}

fn main() {
    let path = std::env::temp_dir().join(format!("walk-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    fs::create_dir(path.join("nested")).unwrap();
    fs::write(path.join("other"), b"").unwrap();
    for i in 0..32 {
        fs::write(path.join(format!("nested/{i}-é.contract")), [i; 13]).unwrap();
    }
    let root = Directory::root(path.to_str().unwrap(), false).unwrap();
    let mut walk = Walk {
        state: ffi::fs_directory_walk().unwrap(),
        frames: [ffi::Directory::default(); 3],
        bytes: vec![],
    };
    assert_eq!(walk.call(1, path.to_str().unwrap(), 0), 0);
    for cap in [0, 1, 2, usize::MAX] {
        walk.compare(&root, cap);
    }
    assert_eq!(walk.call(7, "other", 0), 2);
    assert_eq!(walk.call(7, "nested", 0), 3);
    assert_eq!(walk.call(2, "missing", 0), 1);
    assert_eq!(walk.state.error, 2);
    assert_eq!(walk.state.depth, 1);
    assert_eq!(walk.call(2, "nested", 0), 0);
    let child = root.child("nested", false).unwrap();
    fs::rename(path.join("nested"), path.join("moved")).unwrap();
    fs::create_dir(path.join("nested")).unwrap();
    for cap in (0..=33).chain([usize::MAX]) {
        walk.compare(&child, cap);
    }
    let leaf = "5-é.contract";
    assert!(child.read_bounded(leaf, 12).is_err());
    assert_eq!(walk.call(5, leaf, 12), 1);
    assert_eq!(walk.state.error, 10012);
    assert_eq!(walk.call(5, leaf, 13), 0);
    assert_eq!(walk.result(), child.read_bounded(leaf, 13).unwrap());
    assert_eq!(walk.call(3, "", 0), 0);
    walk.check_batch(&["nested".into(), "other".into()]);
    assert_eq!(walk.call(3, "", 0), 0);
    assert_eq!(walk.state.depth, 0);
    assert!(!ffi::fs_directory_begin(&mut walk.state, &mut walk.frames, 3, 0).unwrap());
    fs::remove_dir_all(path).unwrap();
    println!("39 live Directory batches matched stock Rust");
}
