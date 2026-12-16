use contract_lower::LowerError;
include!("private.rs");
fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}
include!("roots.rs");
fn words(xs: &[u32]) -> String {
    hex(&xs.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
mod pack;
use pack::Pack;
include!("fetch.rs");
include!("fetch_private.rs");
include!("fixtures.rs");
mod graph;
mod modules;
mod requests;
mod resources;
fn main() {
    resources::vectors();
    modules::vectors();
    fixtures();
    requests::vectors();
    tool_cases();
    surface::vectors();
    roots();
    fetch_vectors();
    // Keep the reference crate linked even for the private helper slice.
    std::hint::black_box(std::mem::size_of::<LowerError>());
    let mut cases = vec![
        "/", "~", "/~", "/~~", "/~01", "/~11", "/~9", "/a~0/", "/東", "/\0",
    ];
    cases.extend(pointer_cases());
    let mut seed = 1162u32;
    for s in cases {
        println!("pointer\t{}\t{}", hex(s.as_bytes()), pointer_ok(s));
    }
    for _ in 0..32 {
        let mut s = "/".to_string();
        for _ in 0..(seed % 13) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(b"ab/~~012"[(seed >> 29) as usize] as char);
        }
        seed = seed.rotate_left(13);
        println!("pointer\t{}\t{}", hex(s.as_bytes()), pointer_ok(&s));
    }
    modules::admission_boundaries();
    requests::header_boundaries();
}
