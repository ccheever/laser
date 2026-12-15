#[path = "color.rs"]
mod k;
use exact_color::*;

fn check_hue() {
    use HueMethod::*;
    let mut seed = 0xc010_0101u32;
    let mut count = 0;
    for mode in [Shorter, Longer, Increasing, Decreasing] {
        for written in [true, false] {
            for i in 0..4096 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let (a,b) = match i {
                    0 => (0.,-0.), 1 => (0.,180.), 2 => (180.,0.),
                    3 => (0.,180.0000001), 4 => (179.9999999,0.),
                    5 => (30.,30.), 6 => (10.,350.), 7 => (350.,10.),
                    _ => ((seed >> 16) as f64 / 128., (seed & 65535) as f64 / 128.)
                };
                let got = k::color_hue(a,b,mode as u32,written).unwrap();
                assert_eq!(got.to_bits(), hue_arc(a,b,mode,written).to_bits());
                count += 1;
            }
        }
    }
    println!("Matched {count} hue arcs");
}
fn main() {
    check_hue();
    check_named();
}

fn check_named() {
    let mut count = 0;
    for name in include_str!("names.txt").lines() {
        for text in [name.to_owned(),name.to_ascii_uppercase(),format!("{name}x")] {
            let expected = match parse(&text) {
                Some(Parsed::Legacy(c,_))=>u32::from_be_bytes([1,c.r,c.g,c.b]),
                None=>0,
                _=>panic!("{text}"),
            };
            assert_eq!(k::color_named(text.as_bytes()).unwrap(),expected,"{text}");
            count+=1;
        }
    }
    assert_eq!(count,444);
    println!("Matched {count} named cases");
}
