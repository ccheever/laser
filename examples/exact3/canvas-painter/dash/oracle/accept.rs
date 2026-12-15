use exact_canvas_painter_dash::DASHES;

fn main() {
    let edge = [
        0.,
        -0.,
        1.,
        -1.,
        1e-46,
        1e-30,
        3e38,
        1e308,
        f64::INFINITY,
        f64::NAN,
    ];
    let mut cases = vec![
        vec![],
        vec![1.],
        vec![3., 3e38, 3., 3e38],
        vec![3., 1e308, 3., 1e308],
        vec![1e-46, 1e-46],
        vec![1e-30, 1e-30],
        vec![16777216., 1.],
        vec![1., 1e39],
        vec![4., 2.],
        vec![0.1, 0.1],
    ];
    for x in edge {
        for y in edge {
            cases.push(vec![x, y]);
        }
    }
    let mut seed = 0xd45a_u64;
    for n in 0..64 {
        cases.push(
            (0..n % 9)
                .map(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    f64::from_bits(seed)
                })
                .collect(),
        );
    }
    for case in cases {
        let mut it = case.iter().copied();
        let status = match DASHES.accept(&mut it) {
            Err(_) => 0,
            Ok(None) => 1,
            Ok(Some(_)) => 2,
        };
        assert_eq!(it.next(), None);
        print!("{status}");
        for x in case {
            print!(" {:016x}", x.to_bits());
        }
        println!();
    }
}
