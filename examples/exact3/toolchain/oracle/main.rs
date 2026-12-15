use exact_toolchain::{payload, Result, Target};
use serde_json::json;
use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

#[allow(dead_code)]
mod fixtures {
    include!("fixtures.rs");
    pub fn cases(mut emit: impl FnMut(u32, &str, &[u8])) {
        let arm = 0x0100_000c;
        let good = build_macho64(arm, Some(2));
        for (platform, signed) in [(Some(2),false),(Some(7),false),(None,false),(Some(2),true),(Some(7),true)] {
            let image = build_macho64_with_sig(arm, platform, signed);
            for kind in [8, 9] {
                emit(kind, "Hello.app/Hello", &image);
            }
        }
        for platform in [1, 2, 7] {
            emit(6, "libexact.o", &build_macho64(arm, Some(platform)));
        }
        emit(6, "libexact.o", &build_macho64(0x0100_0007, Some(2)));
        for len in [0, 1, 31, 32, 55, 56] {
            emit(8,"x",&good[..len]);
        }
        for (at, value) in [(0,0u32),(16,2),(20,u32::MAX),(32,0x24),(32,0x1d),(36,7),(36,8),(36,11),(36,12),(36,25)] {
            let mut b = good.clone();
            b[at..at+4].copy_from_slice(&value.to_le_bytes());
            emit(8, "abc", &b);
            emit(2, "bin/exact", &b);
        }
        let mut be = good.clone();
        for word in be.chunks_exact_mut(4) {word.reverse()}
        emit(8, "ø", &be);
        let mut seed = 0x50ef68a5u32;
        for i in 0..32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut b = good.clone();
            b[seed as usize % good.len()] ^= 1 << ((seed>>17)&7);
            emit([2,6,8,9][i%4], "random", &b);
        }
    }
    pub fn bench_input() -> Vec<u8> { build_macho64(0x0100_000c, Some(2)) }
}

fn reference(kind: u32, path: &str, b: &[u8]) -> Result<()> {
    match kind {
        0..=3 => payload::verify_host_executable(b, Target::ALL[kind as usize].tag(), path),
        5 => payload::verify_android_so(b, path),
        6|7 => payload::verify_ios_binary(b, path, kind==7),
        8|9 => payload::verify_ios_unsigned_binary(b, path, kind==9),
        _ => unreachable!(),
    }
}

fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        let b = fixtures::bench_input();
        let now = Instant::now();
        for _ in 0..500_000 {
            if mode=="rust" {
                black_box(reference(black_box(8),"app",black_box(&b))).unwrap();
            } else {
                assert_eq!(xtc::xtc_check(black_box(8),black_box(&b),b"app",&mut []).unwrap(),0);
            }
        }
        println!("{}",now.elapsed().as_nanos());
        return
    }
    fixtures::cases(|kind,path,b| {
        let mut hex=String::new();
        for v in b {write!(&mut hex,"{v:02x}").unwrap()}
        let result=reference(kind,path,b).err().map(|e| (e.code,e.reason,e.remedy));
        println!("{}", json!([kind,path,hex,result]));
    });
}

#[allow(unused_imports)]
mod xtc;
