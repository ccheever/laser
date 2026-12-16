// Compare the live, typed ring independently of the checkpoint reducer.
fn check_tap() -> usize {
    use exact_module_door::streams::LossTolerantRecord::*;
    // The two weakened conjunctions in the precondition both let a
    // zero-length destination past the contract. No row may be consumed.
    let mut header = [0; 15];
    header[6] = 1;
    let mut budget = [3];
    let mut data = [k::MedDelivery::default(); 1];
    for (a, b, c) in [(14, 1, 1), (15, 0, 1), (15, 1, 0)] {
        assert!(matches!(
            k::med_take(&mut header[..a], &[], &mut budget[..b], &mut data[..c]),
            Err(k::LaserError::ContractViolation)
        ));
        assert_eq!(budget, [3]);
    }
    assert_eq!(
        k::med_take(&mut header, &[], &mut budget, &mut data).unwrap(),
        0
    );
    assert_eq!(budget, [0]);
    let mut seed = 0xc010_0001u64;
    let mut steps = 0;
    for capacity in [0, 1, 2, 3, 5, 8, 17, 31, 32, u32::MAX] {
        let mut rust = CaptureSession::new(capacity);
        let mut header = [0; 15];
        assert_eq!(
            k::med_capture(&mut header, 0, capacity.into(), 0, 0, 0).unwrap(),
            0
        );
        let mut rows = vec![];
        let mut dst = [k::MedDelivery::default(); 7];
        for index in 0..100_000 {
            let x = sample(&mut seed);
            if index == 99_997 {
                rust.destroy();
                assert_eq!(k::med_capture(&mut header, 3, 0, 0, 0, 0).unwrap(), 0);
            }
            if index != 99_999 && (index == 99_998 || x & 3 != 0) {
                let chunk = PcmChunk {
                    seq: x,
                    sample_rate_hz: x as u32,
                    channels: (x >> 32) as u8,
                    duration_ms: (x >> 20) as u32,
                    peak_permille: (x >> 40) as u16,
                };
                let value = k::MedSample {
                    seq: chunk.seq,
                    rate: chunk.sample_rate_hz,
                    channels: chunk.channels,
                    duration: chunk.duration_ms,
                    peak: chunk.peak_permille.into(),
                };
                let expected = rust.push_pcm_chunk(chunk);
                loop {
                    let before = header;
                    let code = k::med_offer(&mut header, &mut rows, &value).unwrap();
                    if code > u32::MAX as u64 {
                        assert_eq!(before, header);
                        let next = code as u32;
                        assert!(next as usize > rows.len() && next <= capacity.max(1));
                        rows.resize(next as usize, k::MedSlot::default());
                        continue;
                    }
                    assert_eq!(code, if expected.is_ok() { 0 } else { 1 });
                    break;
                }
            } else {
                let limit = if index == 99_999 {
                    usize::MAX
                } else {
                    (x >> 41) as usize % 26
                };
                let mut budget = [limit as u64];
                let records = rust.drain_pcm_tap(limit);
                let mut checked = 0;
                loop {
                    let n = k::med_take(&mut header, &rows, &mut budget, &mut dst).unwrap();
                    assert!(n > 0 || budget[0] == 0);
                    for row in &dst[..n as usize] {
                        match &records[checked] {
                            Gap {
                                delivery_seq,
                                dropped_count,
                                first_lost_seq,
                                last_lost_seq,
                            } => {
                                assert_eq!(
                                    (row.gap, row.delivery, row.first, row.last, row.dropped),
                                    (
                                        1,
                                        *delivery_seq,
                                        *first_lost_seq,
                                        *last_lost_seq,
                                        *dropped_count
                                    )
                                );
                            }
                            Item {
                                producer_seq,
                                delivery_seq,
                                value,
                            } => {
                                let a = row.slot.sample;
                                assert_eq!(
                                    (row.gap, row.delivery, row.slot.producer),
                                    (0, *delivery_seq, *producer_seq)
                                );
                                assert_eq!(
                                    (a.seq, a.rate, a.duration, a.channels, a.peak),
                                    (
                                        value.seq,
                                        value.sample_rate_hz,
                                        value.duration_ms,
                                        value.channels,
                                        u32::from(value.peak_permille)
                                    )
                                );
                            }
                        }
                        checked += 1;
                    }
                    if budget[0] == 0 {
                        break;
                    }
                }
                assert_eq!(checked, records.len());
            }
            steps += 1;
        }
    }
    steps
}
