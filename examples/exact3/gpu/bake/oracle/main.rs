#![allow(dead_code)]
#[path="owned/reflect_table.rs"] mod reflect_table;
#[path="owned/dxc.rs"] mod dxc;
#[path="owned/diagnostic.rs"] mod diagnostic;
#[path="owned/pipeline.rs"] mod pipeline;
#[path="owned/required.rs"] mod required;
#[allow(unused_imports)]
#[path="owned/libraries.rs"] mod libraries;
mod generated;
mod coordinate;
#[path="owned/messages.rs"] mod messages;
#[path="owned/reading.rs"] mod reading;
#[path="owned/projection.rs"] mod projection;
#[allow(unused_imports)]
mod streaming {include!(concat!(env!("S"),"/stream/streaming.rs"));}
mod reflection;
use exact_gpu_bake::bake_metal;
mod metal;
mod recording;
mod samplers;
mod tools;
mod validator;
mod variants;
fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn list(w: &[u32]) -> String {
    if w.is_empty() { "-".into() } else { words(w) }
}
use original::match_coordinate_type;
use std::{hint::black_box, time::Instant};
include!(concat!(env!("S"), "/abi/bake.rs"));
include!(concat!(env!("S"), "/fixtures.rs"));

fn cases() -> Vec<Vec<u32>> {
    let mut cases = vec![
        module(false, &[[4, 4], [5, 5], [4, 5]]),
        module(true, &[[4, 4], [5, 4]]),
        module(false, &[]),
        module(false, &[[4, 4], [4, 4]]),
        module(false, &[[5, 4]]),
        vec![0; 5],
    ];
    // Wrong opcode, width, sign, element type, value or composite type.
    for (i, v) in [
        (5, 262164),
        (7, 16),
        (8, 2),
        (12, 2),
        (14, 4),
        (15, 1),
        (17, 262186),
        (18, 9),
        (20, 2),
        (25, 327725),
        (26, 7),
        (29, 5),
    ] {
        let mut w = module(false, &[[4, 4]]);
        w[i] = v;
        cases.push(w);
    }
    for args in [vec![3, 8], vec![3, 8, 4], vec![3, 8, 4, 4, 4, 4]] {
        let mut w = module(false, &[]);
        w.extend(op(Op::ConstantComposite, &args));
        cases.push(w);
    }
    let mut w = module(false, &[]);
    w.extend(op(Op::Constant, &[1, 8, 1]));
    w.extend(op(Op::ConstantComposite, &[3, 9, 4, 8]));
    cases.push(w);
    let mut w = module(false, &[]);
    w.extend(op(Op::Constant, &[9, 8, 1]));
    w.extend(op(Op::ConstantComposite, &[3, 7, 4, 4]));
    cases.push(w);
    let mut seed = 87231u32;
    for _ in 0..12 {
        cases.push(random(&mut seed));
    }
    cases.extend(coordinate::boundaries());
    cases
}

fn random(seed: &mut u32) -> Vec<u32> {
    let mut next = || {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        *seed >> 8
    };
    let mut w = module(next() % 2 == 0, &[]);
    w[3] = 256 + next();
    for i in 0..next() % 14 {
        let mut args = vec![if next() % 3 == 0 { 7 } else { 3 }, 16 + i];
        for _ in 0..next() % 5 {
            args.push(4 + next() % 2);
        }
        w.extend(op(Op::ConstantComposite, &args));
        if next() % 5 == 0 {
            w.extend(op(Op::Nop, &[]));
        }
    }
    w
}

fn words(w: &[u32]) -> String {
    w.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}

fn bench(k: bool, cases: &[Vec<u32>]) -> (u128, u64) {
    let start = Instant::now();
    let mut total = 0;
    for input in cases.iter().cycle().take(100000) {
        let mut w = black_box(input).clone();
        if k {
            adapter::match_coordinate_type(&mut w)
        } else {
            match_coordinate_type(&mut w)
        }
        total += black_box(&w).len() as u64;
    }
    (start.elapsed().as_nanos(), total)
}

fn main() {
    validator::instrument();
    if tools::tool() {
        return;
    }
    let cases = cases();
    match std::env::args().nth(1).as_deref() {
        Some(mode @ ("rust" | "k")) => println!("{:?}", bench(mode == "k", &cases)),
        Some("bench") => {
            for i in 0..10 {
                let a = bench(i % 2 == 1, &cases);
                let b = bench(i % 2 == 0, &cases);
                assert_eq!(a.1, b.1);
                let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
                println!(
                    "coordinate 100000 Rust_ns={} K_ns={} words={}",
                    r.0, k.0, k.1
                );
            }
        }
        Some("messages_vectors") => messages::run(35, true),
        Some("messages") => messages::run(std::env::args().nth(2).unwrap().parse().unwrap(), false),
        Some("diagnostic") => diagnostic::run(std::env::args().nth(2).unwrap().parse().unwrap(),false),
        Some("diagnostic_vectors") => diagnostic::run(42,true),
        Some("pipeline") => pipeline::run(std::env::args().nth(2).unwrap().parse().unwrap(),false),
        Some("pipeline_vectors") => pipeline::run(50,true),
        Some("required") => required::run(std::env::args().nth(2).unwrap().parse().unwrap(),false),
        Some("required_vectors") => required::run(36,true),
        Some("libraries") => libraries::run(std::env::args().nth(2).unwrap().parse().unwrap()),
        Some("libraries_vectors") => libraries::vectors(),
        Some("census") => ledger::census(std::env::args().nth(2).unwrap().parse().unwrap(),false),
        Some("census_vectors") => ledger::census(16,true),
        Some("generated")=>generated::run(std::env::args().nth(2).unwrap().parse().unwrap()),
        Some("reading") => reading::run(std::env::args().nth(2).unwrap().parse().unwrap(),false),
        Some("reading_vectors") => reading::run(18,true),
        Some("projection") => projection::run(std::env::args().nth(2).unwrap().parse().unwrap(),false),
        Some("projection_vectors") => projection::run(8,true),
        Some("dxc") => dxc::run(std::env::args().nth(2).unwrap().parse().unwrap(),false),
        Some("dxc_vectors") => dxc::run(24,true),
        Some("reflect_table") => {let n=std::env::args().nth(2).unwrap().parse().unwrap();reflect_table::run(n,false)},
        Some("reflect_table_vectors") => reflect_table::run(12,true),
        Some("hlsl") => samplers::scale(),
        Some("grammar") => coordinate::grammar(std::env::args().nth(2).unwrap().parse().unwrap()),
        Some("growth") => coordinate::growth(),
        Some("streaming_vectors")=>{
            for input in cases {
                let mut expected=input.clone();match_coordinate_type(&mut expected);
                println!("stream {} {}",words(&input),words(&expected));
            }
        }
        Some("streaming")=>{
            let n:usize=std::env::args().nth(2).unwrap().parse().unwrap();
            let mut seed=4071;
            for i in 0..n {
                let input=random(&mut seed);
                let mut expected=input.clone();
                let mut actual=input.clone();
                match_coordinate_type(&mut expected);
                adapter::segmented(&mut actual,1+i%63);
                assert_eq!(actual,expected,"{i} {input:?}");
            }
            let mut actual=module(false,&[[4,4]]);
            actual.resize((1<<20)+9,1<<16);
            let mut expected=actual.clone();
            match_coordinate_type(&mut expected);
            adapter::match_coordinate_type(&mut actual);
            assert_eq!(actual,expected);
            println!("streamed_coordinate {n}");
        }
        Some("scale") => {
            let mut seed = 7891;
            let mut n = 0;
            for _ in 0..1000000 {
                let input = random(&mut seed);
                let mut rust = input.clone();
                let mut k = input.clone();
                match_coordinate_type(&mut rust);
                adapter::match_coordinate_type(&mut k);
                assert_eq!(k, rust, "{input:?}");
                n += 1;
            }
            println!("{n}");
        }
        _ => {
            samplers::vectors();
            validator::vectors();
            reflect::sample_vectors();
            tools::vectors();
            metal::vectors();
            reflection::vectors();
            recording::vectors();
            variants::vectors();
            ledger::vectors();
            for input in cases {
                let mut rust = input.clone();
                match_coordinate_type(&mut rust);
                println!("coordinate {} {}", words(&input), words(&rust));
            }
        }
    }
}
