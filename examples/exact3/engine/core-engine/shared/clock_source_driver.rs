// The clamp body and MAX_CLOCK come from the Rust source pin.
mod k { include!("abi/combined.rs"); }

fn main() {
    let mut reader = k::ce_reader_new().unwrap();
    let mut calls = 0u64;
    for floor in [0., 0.125, 1., 16., MAX_CLOCK] {
        for sample in [-1., -0., 0., 0.125, 1., 16., MAX_CLOCK, MAX_CLOCK + 1., f64::INFINITY, f64::NAN] {
            for purpose in 1..=3 {
                for order in 0..=3 {
                    for stamped in [false, true] {
                        let action = k::ce_reader_begin(&mut reader, 13, 9, purpose, stamped, order, floor).unwrap();
                        if purpose == 3 && (!stamped || order == 3) {
                            assert_eq!(action, 0);
                            assert_eq!(reader.last, calls);
                            continue;
                        }
                        calls += 1;
                        assert_eq!(action, 3);
                        assert_eq!(reader.pending.serial, calls);
                        let answer = k::CeCompletion {
                            serial: calls, epoch: 13, handle: 9, status: 0,
                            count: 1, bytes: sample.to_bits(), payload: 0,
                        };
                        assert_eq!(k::ce_reader_complete(&mut reader, &answer).unwrap(), 0);
                        let expected = if purpose == 2 { sample } else { clamp_clock(sample, floor) };
                        assert_eq!(reader.reading, expected.to_bits());
                        assert_eq!(k::ce_reader_complete(&mut reader, &answer).unwrap(), 2);
                    }
                }
            }
        }
    }
    println!("{calls}");
}
