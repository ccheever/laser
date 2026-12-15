use std::hint::black_box;
use std::time::Instant;
mod k { include!(env!("VOCAB_ABI")); }

fn main() {
    let raw=include_str!("vectors.tsv");
    let words:Vec<_>=raw.lines().map(|l| l.split('\t').nth(1).unwrap()).collect();
    let sample=|laser:bool| {
        let now=Instant::now();
        let mut n=0u64;
        for _ in 0..5000 {
            for word in &words {
                let s=black_box(*word);
                let yes=if laser {k::cl_dataset_is_word(s.as_bytes()).unwrap()} else {contract_lower::dataset::is_word(s)};
                n+=u64::from(yes);
            }
        }
        (now.elapsed().as_nanos(),n)
    };
    println!("pair,rust_ns,k_ns,accepted");
    for i in 0..7 {
        let a=sample(i%2!=0);
        let b=sample(i%2==0);
        assert_eq!(a.1,b.1);
        let (rust,k)=if i%2==0 {(a,b)} else {(b,a)};
        println!("{i},{},{},{}",rust.0,k.0,k.1);
    }
}
