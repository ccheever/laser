include!("reference.rs");
mod k {
    include!(env!("ROUTE_BINDINGS"));
}

fn main() {
    use std::{hint::black_box, time::Instant};
    let mode = std::env::args().nth(1).unwrap();
    let pair: (String, String) =
        serde_json::from_str(&io::stdin().lock().lines().next().unwrap().unwrap()).unwrap();
    let bytes = pair.0.as_bytes();
    let expected: V = serde_json::from_str(&pair.1).unwrap();
    let mut h = vec![0u32; 131072];
    let mut dst = vec![0u8; 32768];
    let once = || {
        let q: V = serde_json::from_slice(black_box(bytes)).unwrap();
        serde_json::to_vec(&reference(&q)).unwrap()
    };
    if mode == "rust" {
        assert_eq!(serde_json::from_slice::<V>(&once()).unwrap(), expected);
    } else {
        assert_eq!(mode, "k");
        let n = k::route_run(bytes, &mut dst, &mut h).unwrap() as usize;
        assert_eq!(serde_json::from_slice::<V>(&dst[..n]).unwrap(), expected);
    }
    let start = Instant::now();
    let mut total = 0;
    for _ in 0..200 {
        if mode == "rust" {
            total += black_box(once()).len();
        } else {
            let n = k::route_run(black_box(bytes), &mut dst, &mut h).unwrap() as usize;
            total += black_box(&dst[..n]).len();
        }
    }
    let ns = start.elapsed().as_nanos();
    assert_eq!(total, 200 * pair.1.len());
    println!("corpus-navigation {mode} 200 traces {ns} ns, {} input bytes, {total} output bytes, {} K region bytes",bytes.len(),h[4]*4);
}
