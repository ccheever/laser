// Appended in scratch to reach the two private resource types.
#[allow(unsafe_code, dead_code, unused_imports)]
mod k {
    include!(env!("GC_LISTS_ABI"));
}

fn compare(mb: u32, records: bool, src: &[u8]) {
    let size = mb << 20;
    assert_eq!(k::gc_integration_lists(src, records, size).unwrap(), 0);
    println!("{mb} {records} {} {}", src.len(), data::fnv1a(src));
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("generated") {
        let n = std::env::args().nth(2).unwrap().parse().unwrap();
        for records in [false, true] {
            generated(n, records);
        }
        return;
    }
    for mb in std::env::args().skip(1).map(|x| x.parse::<u32>().unwrap()) {
        let sim = Sim::new::<Lists>(mb, 1, Identity::default()).unwrap();
        let saved = sim.save();
        let loaded = Sim::load::<Lists>(&saved).unwrap();
        let w = loaded.world();
        let bytes = data::encode(&w.resource::<Bytes>().bytes);
        let records = data::encode(&w.resource::<Records>().records);
        let list = data::decode::<Vec<u8>>(&bytes).unwrap();
        let small = data::decode::<Vec<Small>>(&records).unwrap();
        assert_eq!(data::encode(&list), bytes);
        assert_eq!(data::encode(&small), records);
        compare(mb, false, &bytes);
        compare(mb, true, &records);
    }
    for n in [0_u32, 1, 2, 3, 255, 256, 1024] {
        let b = (0..n).map(|i| (i * 7) as u8).collect::<Vec<_>>();
        let s = (0..n / 3)
            .map(|i| Small {
                kind: i as u8,
                at: (i >> 8) as u16,
            })
            .collect::<Vec<_>>();
        for (records, wire) in [(false, data::encode(&b)), (true, data::encode(&s))] {
            let hex = wire.iter().map(|x| format!("{x:02x}")).collect::<String>();
            println!("prefix {records} {n} {hex}");
        }
    }
}

// The adapter-free list oracle compares the fixture's status. Input
// corruption and length errors are separate from valid non-fixture rows.
fn generated(count: usize, records: bool) {
    let mut state = 0x7edc_ba98_7654_3210_u64;
    let mut totals = [0usize; 5];
    for case in 0..count {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n = (state >> 32) as u32 % 66;
        let mut wire = if records {
            data::encode(
                &(0..n / 3)
                    .map(|i| Small {
                        kind: i as u8,
                        at: (i >> 8) as u16,
                    })
                    .collect::<Vec<_>>(),
            )
        } else {
            data::encode(&(0..n).map(|i| (i * 7) as u8).collect::<Vec<_>>())
        };
        let mut expected_size = n;
        match case % 8 {
            0 => wire.truncate((state as usize >> 8) % wire.len()),
            1 => wire.extend_from_slice(&state.to_le_bytes()),
            2 => wire[..4].copy_from_slice(&u32::MAX.to_le_bytes()),
            3 if wire.len() > 4 => {
                let at = 4 + (state as usize >> 8) % (wire.len() - 4);
                wire[at] ^= (state >> 40) as u8;
            }
            4 => expected_size += 3,
            5 => wire.truncate(case / 8 % 4),
            _ => {}
        }
        let decoded = if records {
            data::decode::<Vec<Small>>(&wire).map(|items| {
                items
                    .iter()
                    .enumerate()
                    .all(|(i, x)| x.kind == i as u8 && x.at == (i >> 8) as u16)
            })
        } else {
            data::decode::<Vec<u8>>(&wire)
                .map(|items| items.iter().enumerate().all(|(i, &x)| x == (i * 7) as u8))
        };
        let expected = match decoded {
            Err(data::DecodeError::End { .. }) => 1,
            Err(data::DecodeError::Invalid { .. }) => 2,
            Err(e) => panic!("{case} {records} {wire:?} {e}"),
            Ok(_) if n != expected_size => 3,
            Ok(false) => 4,
            Ok(true) => 0,
        };
        let got = k::gc_integration_lists(&wire, records, expected_size).unwrap();
        assert_eq!(got, expected, "{case} {records} {expected_size} {wire:?}");
        totals[got as usize] += 1;
    }
    assert!(totals.iter().all(|n| *n > 0));
    println!(
        "generated {records} {} {} {} {} {}",
        totals[0], totals[1], totals[2], totals[3], totals[4]
    );
}
