// Functions from the pinned crate are copied verbatim into original.rs.
include!("original.rs");
include!("harvest_pages.rs");
include!("harvest_values.rs");
include!("harvest_scenarios.rs");
include!("harvest_preview.rs");
include!("harvest_why.rs");
include!("generated.rs");
static SKIP:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
use std::hint::black_box;

fn segment(s: &[u8]) -> u32 {
    let Ok(s) = std::str::from_utf8(s) else { return 6 };
    match validate_segment(s) {
        Ok(()) => 0,
        Err("path segment cannot be empty") => 1,
        Err("path segment cannot be `.` or `..`") => 2,
        Err("path segment cannot contain `/`, `\\`, `?`, `#`, or NUL") => 3,
        Err("path segment cannot contain ASCII control characters") => 4,
        Err("path segment cannot be a dot segment") => 5,
        Err(e) => panic!("{e}"),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    if std::env::args().nth(1).as_deref()==Some("links") {link_growth(); return;}
    if std::env::args().nth(1).as_deref()==Some("generated") {
        let count=std::env::args().nth(2).unwrap().parse().unwrap();
        SKIP.store(std::env::args().nth(3).unwrap_or_default().parse().unwrap_or(0),std::sync::atomic::Ordering::Relaxed);
        generated(count); return;
    }
    let mut corpus: Vec<Vec<u8>> = Vec::new();
    for bad in BAD {
        let src = format!(include_str!("route.txt"), bad=bad);
        let err = contract::compile(&src).unwrap_err();
        assert_eq!(err.id, "route-pages-invalid-segment");
        corpus.push(bad[1..bad.len()-1].as_bytes().to_vec());
    }
    for s in [".","...","%2E","%2e",".%2e","%2E.","%2E%2e","%2E%2E.",
        ".%2E.",".a","%2f","\\","a#b","\x01/","\0","\x1f"," ","~","\x7f","é","🧩","a\n"] {
        corpus.push(s.as_bytes().to_vec());
    }
    for c in 0..=127 { corpus.push(vec![c]); }
    corpus.extend([vec![0xff],vec![0xc0,0x80],vec![0xf0,0x90]]);
    let mut seed = 0x1235u32;
    for _ in 0..48 {
        let mut v=vec![];
        for _ in 0..seed%16 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            v.push((seed>>25) as u8);
        }
        corpus.push(v);
        seed=seed.wrapping_add(1);
    }
    if let Some(mode) = std::env::args().nth(1) {
        let mut sum = 0u64;
        let start = std::time::Instant::now();
        for _ in 0..2000 {
            for s in &corpus {
                sum+=black_box(if mode=="rust" { segment(black_box(s)) }
                    else { k::cli_validate_segment(black_box(s)).unwrap() }) as u64;
            }
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }
    page_vectors();
    assertion_vectors();
    scenario_vectors();
    preview_vectors();
    why_vectors();
    message_vectors();
    page_error_vectors();
    pass_vectors();
    turn_vectors();
    name_vectors();
    selection_vectors();
    for s in &corpus { println!("segment\t{}\t{}", hex(s), segment(s)); }
    for value in values() {
        let copy=value.clone();
        println!("payload\t{}\t{}",hex(&prefix(&value)),hex(&prefix(&copy)));
    }
    link_vectors();
    lease_vectors();
}
mod k { include!("negative.rs"); }
