use exact_data_seam::Request;
use std::{hint::black_box, time::Instant};
include!(concat!(env!("TMPDIR"), "/abi/seam.rs"));

fn batch(k: bool) -> (u128, usize) {
    let names = [
        "feed",
        "a",
        "feed-2",
        "a-",
        "",
        "Feed",
        "2feed",
        "feed_name",
        "feed.name",
        "feed\n",
        "fée",
    ];
    let mut count = 0;
    let mut request = Request::get("");
    let start = Instant::now();
    for _ in 0..50000 {
        for name in names {
            request.preload = Some(name.into());
            let q = black_box(&request);
            let valid = if k {
                seam_request_http_preload(q.preload.as_ref().unwrap().as_bytes()).unwrap()
            } else {
                q.preload_refusal().is_none()
            };
            count += black_box(valid) as usize;
        }
    }
    (start.elapsed().as_nanos(), count)
}

fn main() {
    for i in 0..10 {
        let a = batch(i % 2 == 1);
        let b = batch(i % 2 == 0);
        assert_eq!((a.1, b.1), (200000, 200000));
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        println!("{i},{},{}", r.0, k.0);
    }
}
