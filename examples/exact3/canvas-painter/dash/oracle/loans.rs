#[path = "adapter/cursor.rs"]
mod cursor;
#[path = "adapter/dash.rs"]
mod dash;

use exact_canvas_painter::dashes::{Pattern, Stroke};
use exact_canvas_painter_dash::DASHES;
use exact_gpu_painter::{Allowance, Path, Transform};

// Check exhaustion without allocating according to the hint. A misleading
// hint used to make the adapter return before visiting even the first item.
struct Hinted(std::vec::IntoIter<f64>);
impl Iterator for Hinted {
    type Item = f64;
    fn size_hint(&self) -> (usize, Option<usize>) {
        (usize::MAX, None)
    }
    fn next(&mut self) -> Option<f64> {
        self.0.next()
    }
}

// The acceptance input is a stream of floats. Mix arbitrary words with
// ties, tiny magnitudes and long intervals near the single-precision cap.
fn generated() {
    let mut seed = 0x132c_f876_1309_473au64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    let special = [
        0.,
        -0.,
        1.,
        1.5,
        16_777_216.,
        1e-46,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
    ];
    let mut counts = [0u64; 3];
    for i in 0..1_000_000 {
        let n = usize::try_from(next() >> 60).unwrap();
        let mut words = [0u64; 15];
        for w in &mut words[..n] {
            let r = next();
            *w = match i % 4 {
                0 => r,
                1 => r & (u64::MAX >> 1),
                2 => special[usize::try_from(r % 9).unwrap()].to_bits(),
                _ => f64::from(f32::from_bits(u32::try_from(r >> 33).unwrap())).to_bits(),
            };
        }
        let input = &words[..n];
        let mut iter = input.iter().copied().map(f64::from_bits);
        let expected = match DASHES.accept(&mut iter) {
            Err(_) => 0,
            Ok(None) => 1,
            Ok(Some(_)) => 2,
        };
        let actual = dash_k::dash_status(input).unwrap();
        assert_eq!(actual, expected, "case {i} {input:x?}");
        counts[usize::try_from(actual).unwrap()] += 1;
    }
    assert!(counts.iter().all(|&n| n > 0));
    println!("accept {} {} {}", counts[0], counts[1], counts[2]);
}

fn main() {
    generated();
    let mut hinted = Hinted(vec![1., 1.].into_iter());
    assert!(dash::Dash::new(&mut hinted).unwrap().active());
    assert_eq!(hinted.next(), None);
    let mut invalid = vec![1.; 8194];
    invalid[1] = -1.;
    let mut it = invalid.into_iter();
    assert!(dash::Dash::new(&mut it).is_none());
    assert_eq!(it.next(), None);
    let mut compared = 0;
    for n in [4095, 4096, 4097, 8194] {
        let mut p = Path::new();
        p.move_to(0., 0.);
        for i in 1..n {
            p.line_to(i as f32, 0.);
        }
        let stroke = Stroke {
            path: &p,
            shift: [0.; 2],
            rectangle: false,
            caps: true,
            matrix: Transform::identity(),
            offset: 4096.,
        };
        let input = vec![1.; 8194];
        let k = dash::Dash::new(input.iter().copied()).unwrap();
        let rust = DASHES.accept(&mut input.iter().copied()).unwrap().unwrap();
        for left in [0, 4096, 1_000_000, 1, 1_000_000] {
            let run = |d: &dyn Pattern| {
                let mut a = Allowance(left);
                let r = d.cut(&stroke, &mut a).map(|c| {
                    let points = |v: Vec<[f32; 2]>| {
                        v.into_iter()
                            .map(|p| p.map(f32::to_bits))
                            .collect::<Vec<_>>()
                    };
                    let runs = c
                        .runs
                        .into_iter()
                        .map(|r| (r.closed, points(r.points)))
                        .collect::<Vec<_>>();
                    if left == 1_000_000 {
                        assert!(runs.len() > 1024);
                    }
                    (runs, points(c.dots))
                });
                assert_eq!(r.is_ok(), left == 1_000_000);
                (a.0, r)
            };
            assert_eq!(run(&k), run(rust.as_ref()));
            compared += 1;
        }
    }
    println!("{compared} split loans");
}
