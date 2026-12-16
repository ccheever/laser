// Feed Linux and Darwin directory entries in the order returned by std.
// Compare each published span with PathBuf and byte snapshots kept by the oracle.
include!(env!("FS_PINS_RS"));
use ffi::*;
use std::fs;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

struct Walk {
    state: FsPins,
    rows: Vec<FsPinned>,
    bytes: Vec<u8>,
    stock: Vec<(PathBuf, Vec<u8>)>,
}

impl Walk {
    fn begin(&mut self, op: u32, source: u32, path: &Path, body: &[u8]) -> FsPinResult {
        let n = self.stock.len();
        let p = path.as_os_str().as_bytes();
        assert_eq!(
            fs_pin_begin(
                &mut self.state,
                &mut self.rows,
                &mut self.bytes,
                op,
                source,
                p,
                body
            ),
            Ok(0)
        );
        let request = self.rows[n].result;
        assert_eq!(
            (
                request.session,
                request.generation,
                request.sequence,
                request.op
            ),
            (19, 67, 1 + n as u64, op)
        );
        assert_eq!(self.state.count as usize, n);
        assert_eq!(self.state.pending, op);
        request
    }

    fn path(&self, n: usize) -> &Path {
        let r = self.rows[n];
        let raw = &self.bytes[r.path as usize..][..r.length as usize];
        Path::new(std::ffi::OsStr::from_bytes(raw))
    }

    fn data(&self, n: usize) -> &[u8] {
        let r = self.rows[n];
        &self.bytes[r.data as usize..][..r.bytes as usize]
    }

    fn finish(&mut self, reply: FsPinResult, data: &[u8], expected: &Path, saved: &[u8]) -> u32 {
        let i = self.stock.len();
        assert_eq!(
            fs_pin_finish(
                &mut self.state,
                &mut self.rows,
                &mut self.bytes,
                &reply,
                data
            ),
            Ok(0)
        );
        assert_eq!(self.state.count as usize, i + 1);
        assert_eq!(self.state.pending, 0);
        assert_eq!(self.rows[i].result, reply);
        assert_eq!(
            self.path(i).as_os_str().as_bytes(),
            expected.as_os_str().as_bytes()
        );
        assert_eq!(self.data(i), saved);
        self.stock.push((expected.into(), saved.to_vec()));
        let mut wire = [u64::MAX; 9];
        let id = (i + 1) as u32;
        let ok = fs_pin_surface(&self.state, &mut self.rows, id, &mut wire).unwrap();
        assert_eq!(ok, reply.op <= 50);
        if ok {
            let mut reference = [19, 67, i as u64 + 1, reply.status.into(), 0, 0, 0, 0, 0];
            if reply.status == 0 {
                match reply.op {
                    44 | 48 => {
                        reference[4] = reply.seconds;
                        reference[5] = reply.nanos.into();
                    }
                    47 => reference[4] = u64::from(expected.is_dir()),
                    _ => {}
                }
            }
            assert_eq!(wire, reference);
        }
        id
    }

    fn metadata(&mut self, op: u32, id: u32, path: &Path) {
        use std::os::unix::fs::MetadataExt;
        let mut r = self.begin(op, id, if id == 0 { path } else { Path::new("") }, &[]);
        let meta = fs::symlink_metadata(path).unwrap();
        r.kind = if meta.is_dir() {
            1
        } else if meta.is_file() {
            2
        } else {
            3
        };
        r.seconds = (meta.mtime() as u64) ^ (1 << 63);
        r.nanos = meta.mtime_nsec() as u32;
        r.size = meta.len();
        self.finish(r, &[], path, &[]);
    }

    fn visit(&mut self, source: u32, dir: &Path) {
        let empty = Path::new("");
        let r = self.begin(45, source, if source == 0 { dir } else { empty }, &[]);
        let entries = fs::read_dir(self.path(self.stock.len())).unwrap();
        let parent = self.state.open;
        let opened = self.finish(r, &[], dir, &[]);
        for entry in entries {
            let entry = entry.unwrap();
            let path = entry.path();
            let name = entry.file_name();
            let r = self.begin(46, 0, empty, &[]);
            assert_eq!(self.state.open, opened);
            let id = self.finish(r, name.as_bytes(), &path, name.as_bytes());
            assert_eq!(self.rows[id as usize - 1].parent, opened);
            self.metadata(47, id, &path);
            if path.is_dir() {
                self.visit(id, &path);
                continue;
            }
            self.metadata(48, id, &path);
            let mut read = self.begin(51, id, empty, &[]);
            let mut bytes = fs::read(self.path(self.stock.len())).unwrap();
            read.size = bytes.len() as u64;
            let expected = fs::read(&path).unwrap();
            self.finish(read, &bytes, &path, &expected);
            bytes.fill(0x55);
            if path.extension().is_some_and(|s| s == "rs") {
                let r = self.begin(49, id, empty, &[]);
                let best = self.finish(r, &[], &path, &[]);
                assert_eq!(self.state.best, best);
            }
        }
        let mut end = self.begin(46, 0, empty, &[]);
        end.status = 1;
        self.finish(end, &[], dir, &[]);
        let close = self.begin(50, 0, empty, &[]);
        self.finish(close, &[], dir, &[]);
        assert_eq!(self.state.open, parent);
    }
}

fn main() {
    let base = std::env::temp_dir().join(format!("fs-pins-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    let mut walk = Walk {
        state: fs_pins(19, 67, 0).unwrap(),
        rows: vec![FsPinned::default(); 2048],
        bytes: vec![0; 1 << 20],
        stock: vec![],
    };
    fs::create_dir(base.join("logic")).unwrap();
    // APFS accepts Unicode names. Raw non-UTF8 names remain in the K tests.
    let raw_suffix: &[u8] = if cfg!(target_os = "macos") {
        b"bin"
    } else {
        b"\xff"
    };
    for i in 0..96 {
        let mut leaf = format!("é-{i:03}.").into_bytes();
        leaf.extend_from_slice([b"json".as_slice(), b"rs", b"css", raw_suffix][i % 4]);
        let dir = if i % 3 == 0 {
            base.join("logic")
        } else {
            base.clone()
        };
        let path = dir.join(std::ffi::OsString::from_vec(leaf));
        let expected: Vec<u8> = (0..i * 9).map(|j| (j * 17 + i) as u8).collect();
        let mut payload = expected.clone();
        let mut write = walk.begin(52, 0, &path, &payload);
        payload.fill(0xcc);
        let at = walk.stock.len();
        fs::write(walk.path(at), walk.data(at)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), expected);
        write.size = expected.len() as u64;
        walk.finish(write, &[], &path, &expected);
    }
    walk.metadata(44, 0, &base);
    walk.visit(0, &base);
    let missing = base.join("missing");
    let mut r = walk.begin(51, 0, &missing, &[]);
    r.error = fs::read(&missing).unwrap_err().raw_os_error().unwrap() as u32;
    r.status = 1;
    walk.finish(r, &[], &missing, &[]);
    fs::remove_dir_all(&base).unwrap();
    assert_eq!(walk.state.depth, 0);
    for (i, (path, data)) in walk.stock.iter().enumerate() {
        assert_eq!(walk.path(i), path);
        assert_eq!(walk.data(i), data);
    }
    println!("{} ordered completions matched std::fs", walk.stock.len());
}
