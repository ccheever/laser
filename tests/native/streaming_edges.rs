// Runtime fixture linked to the emitted Rust host module.
fn main() {
    use std::io::{BufRead, Write};
    let path = String::from("/__stream_root__");
    let dir = host::read_dir(&path).unwrap();
    let name = String::from("mutable");
    let file = host::open_read(&dir, &name).unwrap();
    assert_eq!(host::read_line(&file).unwrap(), Some(b"one".to_vec()));
    assert_eq!(host::read_line(&file).unwrap(), None);
    std::fs::OpenOptions::new().append(true).open(format!("{path}/mutable")).unwrap().write_all(b"\ntwo\n").unwrap();
    assert_eq!(host::read_line(&file).unwrap(), Some(vec![]));
    assert_eq!(host::read_line(&file).unwrap(), Some(b"two".to_vec()));
    assert!(host::open_read(&dir, &String::from("fifo")).is_err());
    // read(0) must succeed even after the descriptor has returned an error.
    #[cfg(target_os = "linux")]
    {
        let proc = host::read_dir(&String::from("/proc")).unwrap();
        let mem = host::open_read(&proc, &String::from("self/mem")).unwrap();
        assert!(host::read_bytes(&mem, 1).is_err());
        assert_eq!(host::read_bytes(&mem, 0).unwrap(), b"");
    }
    // Compare the public read(64) path with equivalent buffered span copies.
    // Best of three dampens scheduling noise; additive slack covers small runs.
    let mut best_host = std::time::Duration::MAX;
    let mut best_span = std::time::Duration::MAX;
    for _ in 0..3 {
        let file = host::open_read(&dir, &String::from("budget")).unwrap();
        let start = std::time::Instant::now();
        let mut sum = 0;
        loop {
            let out = std::hint::black_box(host::read_bytes(&file, 64).unwrap());
            if out.is_empty() { break; }
            sum += out.len();
        }
        best_host = best_host.min(start.elapsed());
        assert_eq!(sum, 64 * 1024 * 1024);
        let mut reader = std::io::BufReader::with_capacity(8192, std::fs::File::open(format!("{path}/budget")).unwrap());
        let start = std::time::Instant::now();
        let mut sum = 0;
        loop {
            let chunk = reader.fill_buf().unwrap();
            if chunk.is_empty() { break; }
            let n = chunk.len().min(64);
            let out = std::hint::black_box(chunk[..n].to_vec());
            reader.consume(n);
            sum += out.len();
        }
        best_span = best_span.min(start.elapsed());
        assert_eq!(sum, 64 * 1024 * 1024);
    }
    eprintln!("read64={best_host:?}, span={best_span:?}");
    assert!(best_host <= best_span * 3 + std::time::Duration::from_millis(10));
    println!("edges");
}
