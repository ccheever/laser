// Time a complete operation including storage, UTF-8, the decoded
// dimension, a JSON append and release. Keep Rust's public types.
use exact_kernel_style::{
    row_json::row_json,
    wire::codec::{Reader, Writer},
    Dimension, Edge, RowValue, StyleId, ViewportUnit,
};
use std::{hint::black_box, time::Instant};

fn round_trip(i: usize) -> (Vec<u8>, String) {
    let dim = match i {
        0 => Dimension::Auto,
        1 => Dimension::Points(0.1),
        2 => Dimension::Percent(83.5),
        3 => Dimension::Env(Edge::Bottom, -0.25),
        4 => Dimension::Calc(50., -18.),
        5 => Dimension::Viewport(ViewportUnit::Vmax, 20.),
        _ => Dimension::Points(f32::NAN),
    };
    let mut w = Writer::new();
    w.u32(0);
    w.string("width\u{2605}");
    w.dimension(dim);
    w.put_u32_at(0, w.len() as u32);
    w.pad8();
    let b = w.into_vec();
    let mut r = Reader::new(&b);
    let n = r.u32().unwrap();
    assert_eq!(r.string().unwrap(), "width\u{2605}");
    let mut text = String::new();
    match r.dimension(StyleId::Width, true) {
        Ok(d) => row_json(StyleId::Width, RowValue::Dimension(d), &mut text),
        Err(e) => text.push_str(&format!("{e:?}")),
    }
    assert_eq!(r.position(), n as usize);
    r.align8().unwrap();
    assert!(r.is_empty());
    (b, text)
}
fn batch(n: usize) -> u64 {
    let mut result = 0;
    for _ in 0..n {
        for i in 0..7 {
            let (b, s) = black_box(round_trip(black_box(i)));
            result += (b.len() + s.len()) as u64;
        }
    }
    result
}
fn main() {
    for i in 0..7 {
        println!("{:?}", round_trip(i));
    }
    black_box(batch(1000));
    let start = Instant::now();
    let checksum = batch(20000);
    println!("{} {checksum}", start.elapsed().as_nanos());
}
