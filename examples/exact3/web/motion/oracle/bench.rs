use exact_web_motion::Motion;
use std::hint::black_box;
use std::time::Instant;
include!(env!("BINDINGS"));
fn rust_pan(input: &[[f64; 3]; 6]) -> [u64; 2] {
    let mut m = Motion::new();
    for (i, &[x, y, ms]) in input.iter().enumerate() {
        m.pan_sample(7, i == 0, x, y, ms);
    }
    let v = m.pan_release(7, 1080.);
    [v.x.to_bits(), v.y.to_bits()]
}
fn k_pan(input: &[[f64; 3]; 6]) -> [u64; 2] {
    let mut edges = [];
    let mut s = [0; 128];
    let mut b = [0; 256];
    let mut a = [0; 17];
    assert_eq!(wm_call(&mut s, &a, &[], &mut b, &mut edges).unwrap(), 1);
    for (i, &[x, y, ms]) in input.iter().enumerate() {
        a[..6].copy_from_slice(&[20, 7, ms.to_bits(), (i == 0) as _, x.to_bits(), y.to_bits()]);
        assert_eq!(wm_call(&mut s, &a, &[], &mut b, &mut edges).unwrap(), 1);
    }
    a[0] = 21;
    a[2] = 1080f64.to_bits();
    assert_eq!(wm_call(&mut s, &a, &[], &mut b, &mut edges).unwrap(), 3);
    [b[1], b[2]]
}
fn main() {
    let input = std::array::from_fn(|i| [100. + 20. * i as f64, 50., 1000. + 16. * i as f64]);
    let expected = rust_pan(&input);
    let measure = |f: fn(&[[f64; 3]; 6]) -> [u64; 2]| {
        let start = Instant::now();
        for _ in 0..20000 {
            assert_eq!(black_box(f)(black_box(&input)), expected);
        }
        start.elapsed().as_nanos()
    };
    println!("{} {}", std::mem::size_of::<Motion>(), (128 + 256 + 17) * 8);
    for round in 0..12 {
        let (r, k) = if round % 2 == 0 {
            (measure(rust_pan), measure(k_pan))
        } else {
            let k = measure(k_pan);
            (measure(rust_pan), k)
        };
        let control = measure(rust_pan);
        if round != 0 {
            println!("{r} {k} {control}")
        }
    }
}
