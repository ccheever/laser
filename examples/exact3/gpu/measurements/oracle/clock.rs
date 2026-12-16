// Appended to the instrumented device harness for independent overflow policies.
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // Replay collisions between checks in both modes. Preserve the first
    // public panic, including values from the offending reply.
    for (first, r) in [
        (false, reply(2, ReplyBody::DeviceLost { generation: 7 })),
        (true, reply(2, ReplyBody::DeviceLost { generation: 7 })),
        (true, reply(2, ReplyBody::PipelineReady(Handle::new(24, 3)))),
        (true, reply(1, ReplyBody::PipelineReady(Handle::new(24, 3)))),
        (false, pixels(2, vec![])),
    ] {
        let mut d = host(vec![vec![r]]);
        let f = canvas::canvas(1, 256, 256);
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if first {
                blocks::first(&mut d, &f);
            } else {
                readback::run(&mut d, SubmissionId(1), &f);
            }
        }))
        .unwrap_err();
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap();
        assert_ne!(message, "unexpected extra poll");
        println!("precedence {first} {message:?}");
    }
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
    for n in [4095, 4096, 4097, 8192, 8193, 65537] {
        let values = (0..n).map(|i| f64::from_bits((i as u64).wrapping_mul(0x9e3779b97f4a7c15)));
        let result = blocks::spread(values);
        println!(
            "spread {n} {:?}",
            result.map(|x| if x.is_nan() {
                f64::NAN.to_bits()
            } else {
                x.to_bits()
            })
        );
    }
    let mut frame = canvas::canvas(1, 256, 256);
    let read = canvas::read(1);
    frame.commands = vec![frame.commands[0].clone(); 8193];
    frame.commands[4095] = read.commands[0].clone();
    frame.commands[8192] = read.commands[0].clone();
    let mut d = host(vec![
        vec![pixels(2, vec![1]), commit(2)],
        vec![pixels(2, vec![3])],
    ]);
    let result = readback::run(&mut d, SubmissionId(2), &frame);
    println!("pages {} {result:?}", d.seen);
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
