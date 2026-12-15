use super::*;
use std::{fs, os::unix::ffi::OsStrExt, path::Path};

struct Trace {
    op: u32,
    input: Vec<u8>,
    log: Vec<u8>,
    seq: u64,
}
impl Trace {
    fn new(op: u32, args: &[u8]) -> Self {
        let mut input = vec![];
        string(&mut input, args);
        Self {
            op,
            input,
            log: vec![],
            seq: 0,
        }
    }
    fn emit(&self, result: &[u8]) {
        record(
            self.op,
            &[&self.input[..], &self.log].concat(),
            7,
            0,
            result,
        );
    }
    fn effect(
        &mut self,
        op: u64,
        h: u64,
        flags: u64,
        path: &str,
        result: u64,
        error: u64,
        bytes: &[u8],
    ) {
        let mut request = vec![2];
        for n in [7, self.seq, op, h, 65, 0, path.len() as u64, flags] {
            request.extend(n.to_le_bytes());
        }
        request.extend(path.as_bytes());
        self.emit(&request);
        for n in [
            7,
            self.seq,
            op,
            h,
            result,
            error,
            self.log.len() as u64 + 64,
            bytes.len() as u64,
        ] {
            self.log.extend(n.to_le_bytes());
        }
        self.log.extend(bytes);
        self.seq += 1;
    }
    fn bundle() -> Self {
        let mut data = vec![];
        string(&mut data, b"fixture/link.map");
        string(&mut data, b"fixture/app");
        data.extend(b"fixture/app/bin");
        Self::new(14, &data)
    }
    fn read(&mut self, bytes: &[u8]) {
        self.effect(8, 0, 0, "fixture/link.map", bytes.len() as u64, 0, bytes);
    }
    fn stat(&mut self) {
        self.effect(4, 0, 0, "fixture/app/bin", 5, 0, b"");
    }
    fn close(&mut self, h: u64) {
        self.effect(3, h, 0, "", 0, 0, b"");
    }
}

#[test]
fn files() {
    let dir = Path::new("fixture/app");
    fs::create_dir_all(dir.join("data")).unwrap();
    let exe = dir.join("bin");
    fs::write(&exe, b"apple").unwrap();
    fs::write(dir.join("data/x"), b"asset").unwrap();
    let path = Path::new("fixture/link.map");
    let map = b"# Object files:\n[0] x.o\n# Symbols:\nx\t2\t[0] foo\n";
    fs::write(path, map).unwrap();
    let mut job = Trace::bundle();
    job.read(map);
    job.stat();
    job.effect(2, 0, 1, "fixture/app", 0, 0, b"");
    job.effect(12, 0, 0, "", 1, 0, b"bin");
    job.effect(4, 0, 1, "fixture/app/bin", 0, 0, b"");
    job.effect(12, 0, 0, "", 1, 0, b"data");
    job.effect(4, 0, 1, "fixture/app/data", 1, 0, b"");
    job.effect(2, 0, 1, "fixture/app/data", 1, 0, b"");
    job.effect(12, 1, 0, "", 1, 0, b"x");
    job.effect(4, 0, 1, "fixture/app/data/x", 0, 0, b"");
    job.effect(4, 0, 0, "fixture/app/data/x", 5, 0, b"");
    job.effect(12, 1, 0, "", 0, 0, b"");
    job.close(1);
    job.effect(12, 0, 0, "", 0, 0, b"");
    job.close(0);
    job.emit(&reply(&lt::of_bundle(path, dir, &exe), ledger_bytes));
    for bundle in ["fixture/app", "fixture/./app/", "fixture/app/.", "/", ""] {
        let p = exact_apple_tool::build::Product {
            bundle: bundle.into(),
            executable: exe.clone(),
            identifier: String::new(),
            executable_bytes: 5,
            bundle_bytes: 10,
            ledger: Ledger::new(),
        };
        let mut product = Trace::new(15, p.bundle.as_os_str().as_bytes());
        if p.bundle.parent().is_some() {
            product.read(map);
        }
        product.emit(&reply(&lt::product_link_map(&p), Clone::clone));
    }
    let bad = b"# Symbols:\nx\t1\t[1] n";
    fs::write(path, bad).unwrap();
    let mut job = Trace::bundle();
    job.read(bad);
    job.stat();
    job.emit(&reply(&lt::of_bundle(path, dir, &exe), ledger_bytes));
    fs::remove_file(path).unwrap();
    let e = fs::read(path).unwrap_err().to_string();
    let mut job = Trace::bundle();
    job.effect(8, 0, 0, "fixture/link.map", u64::MAX, 2, e.as_bytes());
    job.emit(&reply(&lt::of_bundle(path, dir, &exe), ledger_bytes));
    let p = exact_apple_tool::build::Product {
        bundle: dir.into(),
        executable: exe.clone(),
        identifier: String::new(),
        executable_bytes: 5,
        bundle_bytes: 10,
        ledger: Ledger::new(),
    };
    let mut job = Trace::new(15, b"fixture/app");
    job.effect(8, 0, 0, "fixture/link.map", u64::MAX, 2, e.as_bytes());
    job.emit(&reply(&lt::product_link_map(&p), Clone::clone));
    fs::write(path, map).unwrap();
    fs::remove_file(&exe).unwrap();
    let mut job = Trace::bundle();
    job.read(map);
    job.effect(4, 0, 0, "fixture/app/bin", u64::MAX, 2, e.as_bytes());
    job.emit(&reply(&lt::of_bundle(path, dir, &exe), ledger_bytes));
    fs::write(&exe, b"apple").unwrap();
    std::os::unix::fs::symlink("missing", dir.join("data/broken")).unwrap();
    let mut job = Trace::bundle();
    job.read(map);
    job.stat();
    job.effect(2, 0, 1, "fixture/app", 0, 0, b"");
    job.effect(12, 0, 0, "", 1, 0, b"data");
    job.effect(4, 0, 1, "fixture/app/data", 1, 0, b"");
    job.effect(2, 0, 1, "fixture/app/data", 1, 0, b"");
    job.effect(12, 1, 0, "", 1, 0, b"broken");
    job.effect(
        4,
        0,
        1,
        "fixture/app/data/broken",
        u64::MAX,
        2,
        e.as_bytes(),
    );
    job.effect(
        4,
        0,
        0,
        "fixture/app/data/broken",
        u64::MAX,
        2,
        e.as_bytes(),
    );
    job.close(1);
    job.close(0);
    job.emit(&reply(&lt::of_bundle(path, dir, &exe), ledger_bytes));
    fs::remove_dir_all("fixture").unwrap();
}
