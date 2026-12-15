// Inputs only. Instrument a private copy at the two pure call boundaries.
// Keep each test thread's calls in order. Never change a test or its answer.
use std::cell::RefCell;
use std::fs::File;
use std::io::{BufWriter, Write};

thread_local! {
    static TRACE: RefCell<BufWriter<File>> = {
        let thread = std::thread::current();
        let path = std::path::Path::new(env!("GC_TRACE")).join(
            format!("{}-{:?}.bin", std::process::id(), thread.id()));
        let mut file = BufWriter::new(File::create_new(path).unwrap());
        writeln!(file, "{}", thread.name().unwrap_or("worker")).unwrap();
        RefCell::new(file)
    };
}

pub fn roll(seed: u64, purpose: &str, key: [u64; 2], tick: u64, i: u32) {
    TRACE.with_borrow_mut(|file| {
        file.write_all(b"r").unwrap();
        for v in [seed, key[0], key[1], tick] {
            file.write_all(&v.to_le_bytes()).unwrap();
        }
        file.write_all(&i.to_le_bytes()).unwrap();
        bytes(file, purpose.as_bytes());
    });
}

fn bytes(file: &mut BufWriter<File>, input: &[u8]) {
    file.write_all(&u32::try_from(input.len()).unwrap().to_le_bytes())
        .unwrap();
    file.write_all(input).unwrap();
}

pub fn block(operation: u8, input: &[u8]) {
    TRACE.with_borrow_mut(|file| {
        file.write_all(&[operation]).unwrap();
        bytes(file, input);
    });
}
