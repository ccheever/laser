use std::hint::black_box;
mod events {
    include!(concat!(env!("TMPDIR"), "/replace.rs"));
}
include!(concat!(env!("TMPDIR"), "/turn.rs"));
mod k {
    include!(concat!(env!("TMPDIR"), "/webdraw.rs"));
}

fn main() {
    let source = include_str!(concat!(env!("RUST_TREE"), "/web/src/mutation.js"));
    let expected = turn(source, Some(("", true))).unwrap();
    let use_k = std::env::args().nth(1).unwrap() == "k";
    let start = std::time::Instant::now();
    for _ in 0..500 {
        let s = black_box(source);
        if use_k {
            let mut dst = vec![0; source.len() + 256];
            let mut status = [9];
            let n = k::web_draw_turn(s.as_bytes(), b"", 2, &mut status, &mut dst).unwrap();
            assert_eq!(status, [0]);
            assert_eq!(black_box(&dst[..n as usize]), expected.as_bytes());
        } else {
            assert_eq!(black_box(turn(s, Some(("", true))).unwrap()), expected);
        }
    }
    println!("{}", start.elapsed().as_nanos());
}
