use exact_game_core::{Look, Tick, Track};
use exact_game_derive::components;
#[derive(Clone, PartialEq)]
struct Value { a: Track<f32>, b: Track<f32> }
#[derive(Clone, PartialEq)]
struct Still;
components! { looks: [Still], tracks: [Value(a, b)] }
fn track(t: Option<u64>) -> Track<f32> {
    let mut v = Track::constant(0.);
    v.start = Tick(t.unwrap_or(u64::MAX));
    v.ticks = t.is_none() as u32;
    v
}
fn main() {
    assert_eq!(Still.until(), None);
    println!("empty");
    let cases = include!(concat!(env!("TMPDIR"), "/pairs.rs"));
    for (a,b,expected) in cases {
        let got = Value { a: track(a), b: track(b) }.until().map(|v|v.0);
        assert_eq!(expected,got);
        println!("{} {} {} {} {} {}", a.unwrap_or(0), b.unwrap_or(0), a.is_some() as u8,
            b.is_some() as u8, got.unwrap_or(0), got.is_some() as u8);
    }
}
