// Compile the exact module independently for a fast development cycle.
#![allow(dead_code)]
use std::collections::BTreeMap;
type Result<T> = std::result::Result<T,Failure>;
#[derive(Debug)]
struct Failure(String);
impl Failure {
    fn environment(s: impl Into<String>) -> Self { Self(s.into()) }
}
struct Entry;
impl Entry {
    fn recipe_directory(&self) -> Result<&std::ffi::OsStr> { unreachable!() }
}
fn tool_command(p:&str) -> std::process::Command {std::process::Command::new(p)}
mod recipe_runner {include!(concat!(env!("RUST_TREE"),"/apple/tool/src/build/catalogue_recipe_runner.rs"));}
include!("jobs.rs");
#[cfg(not(compare))]
fn main(){harvest(|c,s,n|println!("{c}\t{s}\t{n}"))}

#[cfg(compare)]
mod k { include!(concat!(env!("W"),"/abi/catalogue.rs")); }

#[cfg(compare)]
fn sample(inputs: &[(u64,String,u64)], arm: &str) -> u128 {
    let start=std::time::Instant::now();
    let mut sum=0u64;
    for _ in 0..20000 {
        for (cores,value,_) in std::hint::black_box(inputs) {
            let n=match arm {
                "k"=>k::at_catalogue_jobs(*cores,value.as_bytes()).unwrap(),
                _=>recipe_runner::jobs_for(*cores as usize,value).unwrap_or(0) as u64
            };
            sum=sum.wrapping_add(n);
        }
    }
    let time=start.elapsed().as_nanos();
    assert_eq!(sum, inputs.iter().map(|row|row.2).sum::<u64>()*20000);
    time
}

#[cfg(compare)]
fn main(){
    let mut inputs=Vec::new();
    harvest(|c,s,n| inputs.push((c,s.to_owned(),n)));
    if let Some(arm)=std::env::args().nth(1) {
        println!("{}",sample(&inputs,&arm));
        return;
    }
    generated_output();
    let mut seed=773u32;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let c=1+(seed as usize%256);
        let s=match i%8 {
            0=>format!("+{seed}"),
            1=>format!("-{seed}"),
            2=>format!("{:030}",seed as i32),
            3=>format!("{}{}",seed%123,char::from((seed>>24) as u8)),
            4=>format!("{}{}",seed,seed),
            5=>inputs[seed as usize%inputs.len()].1.clone(),
            6=>format!("{}",seed%300),
            _=>format!("{}",seed as i32),
        };
        assert_eq!(k::at_catalogue_jobs(c as u64,s.as_bytes()).unwrap(),recipe_runner::jobs_for(c,&s).unwrap_or(0) as u64,"{c} {s:?}");
    }
    println!("1000000");
}

#[cfg(compare)]
fn generated_output() {
    let mut seed=0xa991ef23_u32;
    let mut buf=[0u8;48];
    let mut dst=[0u8;144];
    for i in 0..1_000_000 {
        let width=i%49;
        for ch in &mut buf[..width] {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *ch=(seed>>24) as u8;
        }
        if width>3 && i%3==0 {
            buf[0]=b' ';
            buf[width-1]=b'\t';
        }
        let raw=&buf[..width];
        let expected=String::from_utf8_lossy(raw);
        let n=k::at_catalogue_output(raw,&mut dst).unwrap();
        assert_eq!(&dst[..n as usize],expected.trim().as_bytes(),"{raw:?}");
    }
}
