mod k {
    include!(concat!(env!("D"), "/v/video.rs"));
}
use std::hint::black_box;
fn main() {
    let mut inputs = Vec::new();
    let mut seed = 1045u32;
    for i in 0..4096 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let suffix = [
            ".mp4", ".M4v#hi", ".MOV", ".webm?y", "?x.mp4", "mp4", ".movx", ".png", "",
        ][i % 9];
        let s = format!("{}{suffix}", "🐚/".repeat((seed % 16) as usize));
        assert_eq!(
            k::md_video(s.as_bytes()),
            Ok(exact_markdown::video(&s) as u32)
        );
        inputs.push(s);
    }
    let start = std::time::Instant::now();
    let mut n = 0;
    for _ in 0..256 {
        for s in &inputs {
            n += if std::hint::black_box(USE_K) {
                k::md_video(black_box(s.as_bytes())).unwrap()
            } else {
                exact_markdown::video(black_box(s)) as u32
            };
        }
    }
    println!("4096 matched, {n} hits, {:?}", start.elapsed());
}
const USE_K: bool = cfg!(k);
