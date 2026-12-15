use std::{hint::black_box, time::Instant};

fn main() {
    let corpus: Vec<_> = include_str!("vectors.tsv").lines().filter_map(|line| {
        let mut a = line.split('\t');
        if a.next()? != "tag" { return None; }
        let hex = a.next()?;
        let bytes = (0..hex.len()).step_by(2)
            .map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        Some((String::from_utf8(bytes).unwrap(), a.next()?=="true"))
    }).collect();
    let run = |k: bool| {
        let now = Instant::now();
        for _ in 0..10000 {
            for (s,want) in &corpus {
                let name = black_box(s.as_str());
                let got = if k { ffi::cl_is_module_tag(name.as_bytes()).unwrap() }
                    else { contract_lower::is_module_tag(name) };
                assert_eq!(black_box(got),*want);
            }
        }
        now.elapsed().as_nanos()
    };
    println!("tags,round,rust_ns,k_ns,rust_control_ns");
    for i in 0..9 {
        let (r,k) = if i%2==0 {(run(false),run(true))}
            else {let k=run(true); (run(false),k)};
        println!("{},{i},{r},{k},{}",corpus.len()*10000,run(false));
    }
}
