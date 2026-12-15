// This example runs the adapter with an empty argv and drives child captures
// through the public APIs. Its own child process never allocates the full data.
use exact_apple_tool as tool;
use std::io::Write;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("emit") => {
            let mut n: usize = args[2].parse().unwrap();
            let chunk = [b'x'; 65536];
            let mut stdout = std::io::stdout().lock();
            while n > 0 {
                let size = n.min(chunk.len());
                stdout.write_all(&chunk[..size]).unwrap();
                n -= size;
            }
        }
        Some("capture") => {
            let size = args[2].parse::<usize>().unwrap();
            let s = tool::run(&args[0], &["emit".into(), args[2].clone()]).unwrap();
            assert_eq!(s.len(), size);
            assert!(s.as_bytes().iter().all(|&b| b == b'x'));
        }
        Some("file") => {
            let size = args[2].parse::<u64>().unwrap();
            let path = tool::root().join("target/audit-sparse");
            std::fs::File::create(&path).unwrap().set_len(size).unwrap();
            let result = tool::artifact(&path);
            std::fs::remove_file(path).unwrap();
            match result {
                Ok(a) => assert_eq!(a.bytes, size),
                Err(e) => {
                    assert!(size > u32::MAX as u64);
                    assert!(e.to_string().contains("4294967295"));
                    println!("refused {size}");
                }
            }
        }
        _ => unreachable!(),
    }
}
