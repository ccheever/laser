// Unmodified expressions from prepare_inner over supplied dependency results.
#[derive(Clone,Copy)]
enum ColdEntries { Automatic, Full, CompareDeferred }
include!(env!("PRIVATE_POLICY"));

fn main() {
    let mut seed=1243001u32;
    for _ in 0..96 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let flags=seed>>15;
        for cold in 0..3 {
            println!("r {cold} {flags} {}",regions(cold,flags));
        }
    }
    for flags in [0,64+8192+16384,64+128,256+32768+65536,256+512+32768+65536,1024+2048,2048,65535] {
        for cold in 0..3 { println!("r {cold} {flags} {}", regions(cold,flags)); }
    }
    for flags in 0..256 { println!("c {flags} {}", cover(flags)); }
    for flags in 0..16 { println!("f {flags} {}", fallback(flags)); }
}
