use k::DevPair;
use native::HostReply;

// Feed the original JSON projections and compare Rust's derived pair
// formatting, including pending request zero and all reachability values.
fn check_pair() -> usize {
    let mut seed = 0xa434518u64;
    let mut dst = [0; 1024];
    let mut steps = 0;
    for i in 0..1_000_000usize {
        let x = sample(&mut seed);
        let a = if i % 2 == 0 {
            HostReply::Pending {
                request_id: if i % 10 == 0 { 0 } else { x },
            }
        } else {
            HostReply::Done(native::device_info_json(&StaticDeviceInfo {
                os: text(&mut seed, i),
                arch: text(&mut seed, i + 1),
                logical_cpus: x as usize,
            }))
        };
        let b = if i % 4 < 2 {
            HostReply::Pending { request_id: !x }
        } else {
            use ConnectionKind as C;
            HostReply::Done(native::network_state_json(&NetworkSnapshot {
                connection: [C::Unknown, C::None, C::Wifi, C::Cellular, C::Ethernet]
                    [x as usize % 5],
                is_internet_reachable: [None, Some(false), Some(true)][i % 3],
                save_data: x & 1 != 0,
                expensive: x & 2 != 0,
            }))
        };
        let (p, fields, conn) = pair_input(&a, &b);
        let mut n = 0;
        for (j, s) in fields.into_iter().enumerate() {
            let split = s.char_indices().nth(i % 5).map_or(s.len(), |p| p.0);
            for (q, part) in [&s[..split], &s[split..]].into_iter().enumerate() {
                n += k::dev_finish(
                    &p,
                    j == 1,
                    q == 0,
                    q == 1,
                    part.as_bytes(),
                    conn,
                    &mut dst[n..],
                )
                .unwrap() as usize;
            }
        }
        let expected = if matches!((&a, &b), (HostReply::Done(_), HostReply::Done(_))) {
            String::new()
        } else {
            format!("canonical scenario left a call pending: {:?}", (a, b))
        };
        assert_eq!(&dst[..n], expected.as_bytes(), "pair {i}");
        steps += 1;
    }
    steps
}
