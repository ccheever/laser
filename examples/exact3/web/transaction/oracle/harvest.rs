#[cfg(linked)]
extern crate exact_static_web;
#[cfg(linked)]
extern crate exact_plan as pinned_plan;
use std::hint::black_box;
use std::time::Instant;

include!(env!("REFERENCE"));
mod k {
    include!(env!("BINDINGS"));
}

fn span(i: usize, j: usize) -> u64 {
    (i as u64) << 32 | j as u64
}
fn reference(kind: u32, raw: &[u8]) -> u64 {
    let Ok(s) = std::str::from_utf8(raw) else {
        return 6;
    };
    let borrowed = |part: &str| {
        let at = part.as_ptr() as usize - s.as_ptr() as usize;
        span(at, at + part.len())
    };
    match kind {
        0 => extract_tx_script(s)
            .map(borrowed)
            .unwrap_or_else(|e| match e.as_str() {
                "Missing tx boot marker in cold document" => 1,
                "Missing inline script opener before tx boot marker" => 2,
                "Missing inline script closer after tx boot marker" => 3,
                _ => panic!("{e}"),
            }),
        1 => find_tx_script_span(s).map_or(0, |(_, i, j, _)| span(i, j)),
        2 => find_main_iife_span(s).map_or(0, |(_, i, j, _)| span(i, j)),
        3 => find_nav_init_span(s).map_or(0, |n| {
            assert_eq!(n.wrapped_shape, s.as_bytes()[n.expr_start] == b'r');
            span(n.expr_start, n.expr_end)
        }),
        4 => extract_scope_key(s)
            .map(borrowed)
            .unwrap_or_else(|e| match e.as_str() {
                "defer_nav: missing scopeKey" => 4,
                "defer_nav: unterminated scopeKey" => 5,
                _ => panic!("{e}"),
            }),
        _ => 7,
    }
}
fn actual(kind: u32, s: &[u8]) -> u64 {
    k::web_transaction_span(kind, s).unwrap()
}
include!("bench.rs");
fn shipping(s:&str)->u64 {
    find_main_iife_span(s).map_or(0, |(_, i, j, _)| span(i, j))
}
fn sample(f: fn(&str) -> u64, s: &str) -> u128 {
    let t = Instant::now();
    for _ in 0..2000 {
        black_box(f(black_box(s)));
    }
    t.elapsed().as_nanos()
}
#[cfg(linked)]
include!("writers.rs");
#[cfg(linked)]
mod adapter_limits {
    use super::k as transaction_k;
    include!("adapter/bridge.rs");
    pub fn check(){
        let max=u32::MAX as usize;
        assert_eq!(tx_size(max).unwrap(),max);
        assert_eq!(tx_grow(max/2).unwrap(),max-1);
        assert_eq!(tx_grow(max/2+1).unwrap(),max);
        assert_eq!(tx_grow(max-1).unwrap(),max);
        assert_eq!(tx_grow(max).unwrap_err(),TX_LIMIT);
        if let Some(n)=max.checked_add(1){assert_eq!(tx_size(n).unwrap_err(),TX_LIMIT)}
        let mut calls=0;
        assert_eq!(write_tx(0,|dst|{
            calls+=1;
            if dst.len()<4097{return Ok(-1)}
            dst[0]=b'x'; Ok(1)
        }).unwrap(),"x");
        assert_eq!(calls,2);
    }
}
#[cfg(linked)]
include!("writer_fuzz.rs");
#[cfg(linked)]
#[path="../../shared/adapter/file_map.rs"]
mod published;
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    #[cfg(linked)]
    if mode=="region-files" {publication_test::compare();return;}
    #[cfg(linked)]
    if mode=="writer-fuzz" {adapter_limits::check();compare_writers();return;}
    #[cfg(linked)]
    if mode=="virtualized-fuzz" {virtualized::compare();return;}
    #[cfg(linked)]
    if mode=="literal-fuzz" {literals::compare();return;}
    #[cfg(linked)]
    if mode=="lazy-files" {lazy::compare_publication();return;}
    #[cfg(linked)]
    if mode=="lazy-fuzz" {lazy::compare();return;}
    #[cfg(linked)]
    if mode=="timer-fuzz" {timer_cases::compare();return;}
    #[cfg(linked)]
    if mode=="route-fuzz" {route_compare::compare();return;}
    #[cfg(linked)]
    if mode=="graph" {graph::cases();return;}
    #[cfg(linked)]
    if mode=="graph-fuzz" {graph::compare();return;}
    #[cfg(linked)]
    if mode=="writers" {writer_vectors();return;}
    if mode == "patch" {
        for line in include_str!(env!("PATCH")).lines() {
            let f: Vec<_> = line.split('\t').collect();
            let answer = wire_cold_patch(
                f[0].into(),
                f[1] == "1",
                f[2] == "1",
                f[3],
                f[4],
                f[5],
                f[6],
            );
            println!("{line}\t{}", answer.unwrap_or_else(|s| format!("!{s}")));
        }
        return;
    }
    if mode == "bench" {
        let s = "<script>(()=>{const r=0;})();</script>".repeat(100);
        let b = s.as_bytes();
        assert_eq!(actual(2, b), reference(2, b));
        println!("longest-iife 2000 scans of {} bytes, borrowed input and 8-byte output, no heap workspace",b.len());
        assert_eq!(shipping(&s),reference(2,b));
        let reference:fn(&str)->u64=|s|reference(black_box(2),s.as_bytes());
        let actual:fn(&str)->u64=|s|actual(black_box(2),s.as_bytes());
        let b=s.as_str();
        for f in [reference,actual,shipping]{black_box(sample(f,b));}
        println!("first rust_ns k_ns noise_rust_ns shipping_ns");
        for i in 0..8 {
            if i % 2 == 0 {
                println!("rust {} {} {} {}", sample(reference, b), sample(actual, b),sample(reference,b),sample(shipping,b));
            } else {
                let a = sample(actual, b);
                println!("k {} {} {} {}", sample(reference, b), a,sample(reference,b),sample(shipping,b));
            }
        }
        patch_bench();
        return;
    }
    let mut seed = 314159265u32;
    let tokens: &[&[u8]] = &[
        b"<script>(()=>{",
        b"})();</script>",
        b"/*tx.region.boot*/",
        b"const regionViews=new Map(",
        b"let nav=",
        b"routeShape({",
        b"})",
        b";if(start.router",
        b"const scopeKey=",
        b";",
        b"\xff",
        b"{",
        b"}",
        b"",
        b"\0",
        b"\r\n",
        "é".as_bytes(),
        b"{}",
        b"routeShape({})",
        b"let nav={};if(start.router",
    ];
    let mut cases: Vec<Vec<u8>> = include!(env!("FIXTURES"));
    let count = if mode == "fuzz" { 1000000 } else { 40 };
    for _ in 0..count {
        let mut s = vec![];
        for _ in 0..(seed % 12 + 1) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.extend(tokens[(seed >> 12) as usize % tokens.len()]);
        }
        if mode == "fuzz" {
            for kind in 0..5 {
                assert_eq!(actual(kind, &s), reference(kind, &s), "{kind} {s:?}");
            }
        } else {
            cases.push(s)
        }
    }
    if mode == "fuzz" {
        println!("{}", count * 5);
        return;
    }
    for s in cases {
        for x in &s {
            print!("{x:02x}");
        }
        for kind in 0..6 {
            print!("\t{}", reference(kind, &s));
        }
        println!();
    }
}
