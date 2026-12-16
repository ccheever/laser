// Appended to the instrumented device harness for independent overflow policies.
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for which in 0..6 {
        let frame = canvas::canvas(1, 256, 256);
        let mut serial = if which == 2 {
            u64::MAX - 1
        } else if which < 2 {
            u64::MAX
        } else {
            0
        };
        let mut d = host(match which {
            0 => vec![vec![commit(0)]],
            1 => vec![vec![pixels(0, vec![])]],
            2 => vec![vec![commit(u64::MAX)], vec![commit(0)]],
            3 => vec![vec![pixels(1, vec![1]), commit(1)]],
            _ => vec![vec![commit(1)], vec![commit(2)]],
        });
        ffi::set(if which == 4 {
            [1, 0, 0, 0]
        } else if which == 5 {
            [0, u64::MAX, 0, 1]
        } else {
            [0; 4]
        });
        let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match which {
            1 => {
                blocks::drain(&mut d, &mut serial);
                0
            }
            3 => readback::run(&mut d, SubmissionId(1), &frame).len() as u64,
            _ => blocks::block(&mut d, &frame, if which == 0 { 1 } else { 2 }, &mut serial)[0]
                .to_bits(),
        }))
        .map_err(|p| {
            p.downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap()
        });
        println!(
            "{which} {serial} {} {:?} {answer:?}",
            d.seen,
            d.trace.iter().map(|t| t.0).collect::<Vec<_>>()
        );
    }
    for v in [
        vec![],
        vec![f64::from_bits(1)],
        vec![f64::INFINITY, f64::NEG_INFINITY],
        vec![f64::NAN],
        vec![-0.0],
        vec![-0., 0.],
    ] {
        let r = std::panic::catch_unwind(|| blocks::spread(v.iter().copied()))
            .map(|a| {
                a.map(|x| {
                    if x.is_nan() {
                        f64::NAN.to_bits()
                    } else {
                        x.to_bits()
                    }
                })
            })
            .map_err(|_| ());
        println!("{v:?} {r:?}");
    }
}
