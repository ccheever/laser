#[test]
fn meter_capture() {
    use worker_bridge::compiler::host::Session;
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(std::env::var_os("GV_METER").unwrap()).unwrap(),
    );
    let mut seed = 0x1746_89abu32;
    for n in 1..=8 {
        for k in 0..5 {
            let mut order: Vec<_> = (0..n).collect();
            if k == 1 {
                order.reverse()
            } else if k > 1 {
                for i in 1..n {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    order.swap(i, seed as usize % (i + 1));
                }
            }
            let mut s = Session::new(1).unwrap();
            s.create(0).unwrap();
            s.batch(0, 0).unwrap();
            for i in 0..n {
                assert_eq!(s.begin(0, 0, (i % 3 == 0).into(), 1).unwrap(), 1 + i as u64);
            }
            let mut frame = 0;
            let mut reply = [0; 2];
            let mut row = [0; 6];
            for (p, (beside, cpus, nanos, warm)) in
                pipelines::reference_meter(&order).into_iter().enumerate()
            {
                let i = order[p] as u64;
                assert_eq!(s.count(0).unwrap(), p as u32);
                assert_eq!(s.reply(0, i + 1, 123, 0).unwrap(), 0);
                assert!(
                    s.finish(0, i + 1, i + 71, nanos, 2, 4, &mut reply)
                        .unwrap()
                );
                assert_eq!(reply, [123, 0]);
                assert_eq!(s.claim(0,i+1,&mut [0;6]).unwrap(),123);
                assert!(s.read(0, p as u32, &mut row).unwrap());
                assert_eq!(row, [i + 71, nanos, 2, 4, beside as u64, warm as u64]);
                if !warm {
                    frame += nanos;
                }
                assert_eq!(s.nanos(0).unwrap(), frame);
                assert_eq!(s.millis(0).unwrap().to_bits(), (frame as f64 / 1e6).to_bits());
                assert_eq!(
                    cpus,
                    cfg!(any(target_os = "linux", target_os = "android")) as usize
                );
                writeln!(out, "{n} {p} {i} {beside} {nanos} {} {frame}", warm as u32).unwrap();
            }
        }
    }
}
