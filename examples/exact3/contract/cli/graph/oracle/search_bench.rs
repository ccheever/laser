use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;
use std::fs;
include!("ts_file.in");

#[allow(dead_code)]
#[path = "abi/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "abi/tail.rs"]
mod tail;

fn search(base: &Path) -> Option<PathBuf> {
    let text = base.to_string_lossy();
    let mut dst = vec![0; text.len()+10];
    for index in 0.. {
        let n = data::cli_graph_ts_candidate(text.as_bytes(), index, &mut dst).unwrap();
        if n == -4 {return None}
        let path = PathBuf::from(std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap());
        if path.is_file() {return Some(path)}
    }
    unreachable!()
}

fn main() {
    let dir = Path::new("bench-candidates");
    fs::create_dir_all(dir).unwrap();
    let entry=dir.join("app.js");
    let expected=dir.join("app.tsx");
    fs::write(&expected,"").unwrap();
    let inputs=[".json","a.json","bc.json","other.JSON"];
    println!("task,pair,rust_ns,k_ns,repeat_ns");
    for job in ["search200","tables160000"] {
        let sample=|k:bool| {
            let start=Instant::now();
            if job=="search200" {
                for _ in 0..200 {
                    let base=black_box(entry.as_path());
                    let got=if k {search(base)} else {ts_file(base)};
                    assert_eq!(got.as_ref(),Some(&expected));
                }
            } else {
                let mut hits=0usize;
                for n in 0..160000 {
                    let name=black_box(inputs[n%4]);
                    let yes=if k {tail::cli_graph_string_file(name.as_bytes()).unwrap()}
                        else {Path::new(name).extension().is_some_and(|ext|ext=="json")};
                    hits+=yes as usize;
                }
                assert_eq!(hits,80000);
            }
            start.elapsed().as_nanos()
        };
        for i in 0..21 {
            let (r,k)=if i%2==0 {(sample(false),sample(true))} else {let k=sample(true);(sample(false),k)};
            println!("{job},{i},{r},{k},{}",sample(false));
        }
    }
}
