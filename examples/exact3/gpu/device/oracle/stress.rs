use exact_gpu_device::*;
include!(concat!(env!("S"), "/abi/device.rs"));

fn main() {
    let mut stock = Recorder::new(1, Capabilities(0));
    let mut w = vec![0; 4 * 1024 * 1024];
    let mut dst = vec![0; 65536];
    let bad = Frame {
        commands: vec![Command::EndRenderPass],
        bytes: vec![],
    };
    let good = Frame {
        commands: vec![],
        bytes: vec![],
    };
    assert_eq!(ffi::gd_init(&mut w, 1, 0), Ok(true));
    let mark = w[0];
    let frame = encode(&bad);
    for id in 1..=50000 {
        stock.submit(SubmissionId(id), &bad);
        assert_eq!(ffi::gd_submit(&mut w, id, &frame, false), Ok(0));
        assert_eq!(ffi::gd_poll(&mut w, &mut dst, false), Ok(0));
        assert_eq!(&dst[..w[2] as usize], encode_replies(&stock.poll()));
        assert!(stock.frames().is_empty());
        assert_eq!((w[0], w[48], w[49], w[54], w[55]), (mark, 0, 0, 0, 0));
    }
    println!("50000 refusals in 16 MiB, 0 retained words");
    let mut control = vec![0; 32768];
    assert_eq!(ffi::gd_init(&mut control, 1, 0), Ok(true));
    w.truncate(640);
    let mut retries = 0;
    for id in 1..=300 {
        let f = if id % 5 == 0 { &good } else { &bad };
        let raw = encode(f);
        loop {
            match ffi::gd_submit(&mut w, id, &raw, false).unwrap() {
                0 => break,
                112 | 1010 if w.len() < 65536 => {
                    retries += 1;
                    w.resize(w.len() * 2, 0);
                }
                code => panic!("submit {id} failed with {code}"),
            }
        }
        if id % 5 == 0 {
            assert_eq!(ffi::gd_submit(&mut control, id, &raw, false), Ok(0));
        }
        stock.submit(SubmissionId(id), f);
    }
    assert!(retries > 0);
    assert_eq!(ffi::gd_poll(&mut w, &mut dst[..4], false), Ok(10));
    w.resize(w.len() * 2, 0);
    assert_eq!(ffi::gd_poll(&mut w, &mut dst, false), Ok(0));
    assert_eq!(&dst[..w[2] as usize], encode_replies(&stock.poll()));
    assert_eq!(ffi::gd_poll(&mut control, &mut dst, false), Ok(0));
    assert_eq!(w[48] as usize, stock.frames().len());
    assert_eq!(
        (w[0], w[48], w[49], w[54], w[55]),
        (control[0], 60, 0, 0, 0)
    );
    println!("300 interleaved submissions, {retries} retries, retained words match accepted frames alone");
}
