// Use the same TOML version and the same static library as the owner suite.
mod k { include!(env!("BINDINGS")); }
use std::{fmt::Write, hint::black_box, time::Instant};

fn elapsed<T>(f: impl FnOnce() -> T) -> u128 {
    let start=Instant::now();
    black_box(f());
    start.elapsed().as_nanos()
}

fn main() {
    println!("keys,order,k_ns,rust_ns");
    for n in [5000usize,10000,20000,40000] {
        for mode in ["ascending","descending","mixed"] {
            let mut doc=String::new();
            let mut names=Vec::new();
            for i in 0..n {
                let j=match mode {"ascending"=>i,"descending"=>n-i-1,_=>i*7919%n};
                let key=format!("k{j:08}");
                writeln!(doc,"{key} = {j}").unwrap();
                names.push(key);
            }
            let mut t=vec![0;doc.len()];
            let mut e=vec![u32::MAX;13*(n+1)];
            let want=doc.parse::<toml::Table>().unwrap();
            assert_eq!(want.len(),n);
            for sorted in [false,true] {
                let parse=if sorted {k::base_toml_sorted} else {k::base_toml};
                if sorted {names.sort();}
                assert_eq!(parse(doc.as_bytes(),&mut e,&mut t).unwrap(),e.len() as i64);
                let mut off=e[10] as usize;
                for key in &names {
                    assert_ne!(off,0);
                    let at=e[off+2] as usize;
                    assert_eq!(&t[at..at+e[off+4] as usize],key.as_bytes());
                    assert_eq!(e[off],7);
                    assert_eq!(e[off+8] as i64,want[key].as_integer().unwrap());
                    assert_eq!(e[off+9],0);
                    if key==names.last().unwrap() {assert_eq!(e[12] as usize,off);}
                    off=e[off+11] as usize;
                }
                assert_eq!(off,0);
            }
            for i in 0..9 {
                let mut laser=||{
                    let size=k::base_toml_sorted(black_box(doc.as_bytes()),&mut e,&mut t).unwrap();
                    black_box((&e,&t));
                    assert_eq!(size,e.len() as i64);
                };
                let rust=||black_box(&doc).parse::<toml::Table>().unwrap();
                let (a,b)=if i%2==0 {(elapsed(&mut laser),elapsed(rust))}
                  else {let b=elapsed(rust); (elapsed(&mut laser),b)};
                println!("{n},{mode},{a},{b}");
            }
        }
    }
}
