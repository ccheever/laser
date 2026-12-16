include!("abi/tools.rs");
use exact_game_core::{Difference,Section};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let a="a".repeat(900)+"β".repeat(500).as_str();
    let b="a".repeat(900)+"Φ".repeat(500).as_str();
    let rust=|| {
        let d=Difference::at(Section::Arguments,black_box(&a),black_box(&b));
        (d.a,d.b)
    };
    let k=|| {
        let mut x=vec![0;774];
        let mut y=vec![0;774];
        let n=ffi::gc_difference_at(black_box(a.as_bytes()),black_box(b.as_bytes()),&mut x,&mut y).unwrap();
        x.truncate(n as u32 as usize);
        y.truncate((n>>32) as usize);
        (String::from_utf8(x).unwrap(),String::from_utf8(y).unwrap())
    };
    let which=std::env::args().nth(1).unwrap();
    let start=Instant::now();
    for _ in 0..10000 {
        black_box(if which=="rust" {rust()} else {k()});
    }
    let elapsed=start.elapsed().as_nanos();
    assert_eq!(rust(),k());
    println!("{elapsed}");
}
