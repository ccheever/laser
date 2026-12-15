use exact_store_faults::{NativeCut as Oracle, NativeOp};
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
};
#[derive(Default)]
pub struct NativeCut(Oracle, Vec<u8>);
fn bytes(out: &mut Vec<u8>, v: &[u8]) {
    out.extend((u32::try_from(v.len()).unwrap()).to_le_bytes());
    out.extend(v);
}
impl NativeCut {
    fn record(&mut self, op: u8, id: u64, at: usize, key: &Path, data: &[u8]) {
        self.1.push(op);
        self.1.extend(id.to_le_bytes());
        self.1.extend((u32::try_from(at).unwrap()).to_le_bytes());
        bytes(&mut self.1, key.as_os_str().as_encoded_bytes());
        bytes(&mut self.1, data);
    }
    pub fn existing(&mut self, path: PathBuf, id: u64, b: Vec<u8>) {
        self.record(0, id, 0, &path, &b);
        self.0.existing(path, id, b)
    }
    pub fn folder(&mut self, path: PathBuf) {
        self.record(1, 0, 0, &path, &[]);
        self.0.folder(path)
    }
    pub fn previous_owner(&mut self, b: Vec<u8>) {
        self.record(2, 0, 0, Path::new(""), &b);
        self.0.previous_owner(b)
    }
    pub fn lose_directory(&mut self, p: &Path) {
        self.record(3, 0, 0, p, &[]);
        self.0.lose_directory(p)
    }
    pub fn lose(&mut self, id: u64) {
        self.record(4, id, 0, Path::new(""), &[]);
        self.0.lose(id)
    }
    pub fn step(&mut self, op: &NativeOp) {
        use NativeOp::*;
        let none = Path::new("");
        match op {
            Create(i, p) => self.record(5, *i, 0, p, &[]),
            Write(i, a, v) => self.record(6, *i, *a, none, v),
            Truncate(i, n) => self.record(7, *i, *n, none, &[]),
            Sync(i) => self.record(8, *i, 0, none, &[]),
            Rename(i, p, q) => self.record(9, *i, 0, p, q.as_os_str().as_encoded_bytes()),
            Unlink(p) => self.record(10, 0, 0, p, &[]),
            Mkdir(p) => self.record(11, 0, 0, p, &[]),
            Rmdir(p) => self.record(12, 0, 0, p, &[]),
            Directory(p) => self.record(13, 0, 0, p, &[]),
            Read(p) => self.record(14, 0, 0, p, &[]),
            Exists(p) => self.record(15, 0, 0, p, &[]),
            Claim(p) => self.record(16, 0, 0, p, &[]),
        }
        self.0.step(op)
    }
    pub fn images(&self, root: &Path, mut visit: impl FnMut(BTreeMap<String, Vec<u8>>)) {
        let before = (self.0.sampled(), self.0.masked());
        let mut output = vec![];
        self.0.images(root, |map| {
            output.extend((u32::try_from(map.len()).unwrap()).to_le_bytes());
            for (k, v) in &map {
                bytes(&mut output, k.as_bytes());
                bytes(&mut output, v);
            }
            visit(map)
        });
        let mut v = vec![];
        bytes(&mut v, root.as_os_str().as_encoded_bytes());
        bytes(&mut v, &self.1);
        bytes(&mut v, &output);
        v.extend((u32::try_from((self.0.sampled() - before.0)).unwrap()).to_le_bytes());
        v.extend((u32::try_from((self.0.masked() - before.1)).unwrap()).to_le_bytes());
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(std::env::var("CUTS").unwrap())
            .unwrap()
            .write_all(&v)
            .unwrap()
    }
    pub fn sampled(&self) -> usize {
        self.0.sampled()
    }
}
#[test]
fn extra_cuts() {
    use NativeOp::*;
    let mut c = NativeCut::default();
    let root = Path::new("/s");
    c.existing("/s/log".into(), 1, vec![1, 2, 3]);
    c.folder("/s/sub".into());
    c.step(&Create(5, "/s/sub/a".into()));
    c.step(&Directory("/s/sub".into()));
    c.step(&Rename(5, "/s/sub".into(), "/s/dir".into()));
    c.step(&Write(1, 3, vec![6, 7, 8, 9]));
    c.step(&Truncate(1, 5));
    c.images(root, |_| {});
    c.step(&Sync(1));
    c.step(&Write(1, 0, vec![7; 13]));
    c.lose(1);
    c.step(&Unlink("/s/log".into()));
    c.images(root, |_| {});
    let mut c = NativeCut::default();
    c.existing("/s/data".into(), 9, vec![3; 18]);
    c.previous_owner(vec![13; 128]);
    c.step(&Write(9, 0, vec![4; 513]));
    c.images(root, |_| {});
}

#[cfg(unix)]
#[test]
fn paths() {
    use std::os::unix::ffi::OsStrExt;
    use NativeOp::*;
    let raw = |b: &[u8]| PathBuf::from(std::ffi::OsStr::from_bytes(b));
    let root = raw(b"/\xff");
    let mut c = NativeCut::default();
    c.existing(root.join("a//b/./x/."), 1, vec![1]);
    c.existing(root.join("a/b/x"), 2, vec![2]);
    c.existing(root.join(raw(b"bad\xff")), 3, vec![3]);
    c.existing(root.join("a/../é"), 4, vec![4]);
    c.folder(root.join("a"));
    c.images(&root, |_| {});
    c.step(&Rename(3, root.join(raw(b"bad\xff")), root.join("good")));
    c.step(&Directory(root.join(".")));
    c.step(&Rename(0, root.join("a/."), root.join("other")));
    c.images(&root, |_| {});
    let mut c = NativeCut::default();
    c.existing("/a".into(), 6, vec![6]);
    c.existing("a".into(), 7, vec![7]);
    c.existing("./a".into(), 8, vec![8]);
    c.existing("../a".into(), 9, vec![9]);
    c.images(Path::new(""), |_| {});
    c.images(Path::new("."), |_| {});
    c.images(Path::new("/"), |_| {});
}

// Spellings the component compare must equate and order as Rust's Path does:
// trailing and doubled separators, `.` and `..` components, two-byte names
// that begin with `.`, a name ordered between `..` and other names, the root
// and a rename onto it, and renames of entries still pending (kmutate:
// components.lsrk sf_component/sf_order/sf_parent, names.lsrk sf_names/sf_recent/
// sf_entry/sf_name_cmp).
#[test]
fn spellings() {
    use NativeOp::*;
    let root = Path::new("/s");
    let mut c = NativeCut::default();
    c.step(&Mkdir("/s/d/".into()));
    c.step(&Create(1, "/s/d//f".into()));
    c.step(&Write(1, 0, vec![1]));
    c.step(&Directory("/s".into()));
    c.images(root, |_| {});
    c.step(&Rename(1, "/s/./d/".into(), "/s/e".into()));
    c.step(&Directory("/s/".into()));
    c.images(root, |_| {});
    let mut c = NativeCut::default();
    c.step(&Create(1, "/s/a".into()));
    c.step(&Write(1, 0, vec![1]));
    c.step(&Rename(1, "/s/a".into(), "/s/b".into()));
    c.step(&Create(2, "/s/c".into()));
    c.images(root, |_| {});
    c.step(&Unlink("/s//c".into()));
    c.step(&Rename(1, "/s/b/".into(), "/s/./c".into()));
    c.images(root, |_| {});
    let mut c = NativeCut::default();
    c.step(&Create(1, "/s/.a".into()));
    c.step(&Create(2, "/s/.b".into()));
    c.step(&Create(3, "/s/-".into()));
    c.step(&Create(4, "/s/q/..".into()));
    c.step(&Create(5, "/s/q/-".into()));
    c.step(&Write(2, 0, vec![2]));
    c.images(root, |_| {});
    let mut c = NativeCut::default();
    c.step(&Mkdir("/s/d".into()));
    c.lose_directory(Path::new("/s"));
    c.step(&Rename(1, "/s/d".into(), "/".into()));
    c.step(&Directory("/s".into()));
    c.images(root, |_| {});
    c.images(Path::new("/"), |_| {});
    let mut c = NativeCut::default();
    c.step(&Mkdir("/".into()));
    c.step(&Create(1, "/x".into()));
    c.step(&Directory("".into()));
    c.images(Path::new("/"), |_| {});
    c.images(Path::new(""), |_| {});
    let mut c = NativeCut::default();
    c.step(&Mkdir("/s/d".into()));
    c.step(&Create(1, "/s/d/f".into()));
    c.step(&Rename(2, "/s/d/".into(), "/s/e".into()));
    c.images(root, |_| {});
    let mut c = NativeCut::default();
    c.step(&Mkdir("/s/p".into()));
    c.lose_directory(Path::new("/s"));
    c.step(&Rename(2, "/s//p".into(), "/s/q".into()));
    c.step(&Directory("/s".into()));
    c.images(root, |_| {});
}

// Reads, claims and existence checks change nothing; a write that does not
// start a unit or spans more than eight sectors, and a file grown by truncate
// over a previous owner's bytes (kmutate: native.lsrk sf_native_step/sf_owned,
// images.lsrk sf_masked/sf_project).
#[test]
fn more_cuts() {
    use NativeOp::*;
    let root = Path::new("/s");
    let mut c = NativeCut::default();
    c.existing("/s/log".into(), 1, vec![1; 10]);
    c.step(&Claim("/s/log".into()));
    c.step(&Read("/s/log".into()));
    c.step(&Exists("/s/none".into()));
    c.step(&Write(1, 100, vec![5; 1000]));
    c.images(root, |_| {});
    c.step(&Sync(1));
    c.step(&Write(1, 4096, vec![6; 4600]));
    c.images(root, |_| {});
    let mut c = NativeCut::default();
    c.existing("/s/data".into(), 9, vec![3; 18]);
    c.previous_owner(vec![13; 128]);
    c.step(&Truncate(9, 100));
    c.step(&Write(9, 4096, vec![4; 10]));
    c.images(root, |_| {});
    let mut c = NativeCut::default();
    c.existing("/s/data".into(), 9, vec![3; 18]);
    c.previous_owner(vec![13; 128]);
    c.step(&Truncate(9, 100));
    c.images(root, |_| {});
    let mut c = NativeCut::default();
    c.existing("/s/a".into(), 1, vec![1]);
    c.step(&Rename(1, "/s/a".into(), "/s/b".into()));
    c.images(root, |_| {});
}
