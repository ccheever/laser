use std::hint::black_box;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::time::Instant;

fn rust(p: &Path) -> PathBuf {
    contract::package_admission_path(p)
}

fn k(p: &Path) -> PathBuf {
    let source = p.as_os_str().as_bytes();
    let mut dst = vec![0; source.len() + 15];
    let len = cli_k::cli_package_admission_path(source, &mut dst).unwrap();
    dst.truncate(len.try_into().unwrap());
    std::ffi::OsString::from_vec(dst).into()
}

fn run(batch: &[PathBuf], build: fn(&Path) -> PathBuf) -> u128 {
    let start = Instant::now();
    for _ in 0..5000 {
        for p in batch {
            black_box(build(black_box(p)));
        }
    }
    start.elapsed().as_nanos()
}

fn main() {
    let paths = std::fs::read_to_string("paths.tsv").unwrap();
    let batch: Vec<PathBuf> = paths.lines().map(|line| {
        let s = line.split('\t').nth(1).unwrap();
        let data = (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2],16).unwrap()).collect();
        std::ffi::OsString::from_vec(data).into()
    }).collect();
    let mut capacity = [0,0];
    for p in &batch {
        let a = rust(p);
        let b = k(p);
        assert_eq!(a.as_os_str().as_bytes(), b.as_os_str().as_bytes());
        capacity[0] += a.capacity();
        capacity[1] += b.capacity();
    }
    println!("admission paths, {} calls per batch, total result capacity in bytes per corpus Rust/K {capacity:?}", batch.len()*5000);
    println!("Rust ns, K ns, Rust repeat ns");
    for i in 0..7 {
        let (r,t) = if i%2==0 {
            (run(&batch, rust),run(&batch,k))
        } else {
            let t=run(&batch,k);
            (run(&batch,rust),t)
        };
        println!("{r},{t},{}", run(&batch,rust));
    }
}
