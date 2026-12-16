// The adapter copy in this example reports a full word loan to the
// route selector, forcing ordinary Rust values through the paged path.
// Only the selector sees synthetic lengths. All transfers use real data.
fn page_comparison() {
    use crate::paged as other;
    let limit = u32::MAX as usize;
    for size in [limit / 2 - 1, limit / 2, limit / 2 + 1, limit - 1, limit] {
        assert_eq!(other::grow(size), (2 * size).min(limit));
    }
    use exact_studio::api as st;
    let mut stock = AbandonedStore::new(1, DISK_CAP_BYTES);
    let mut adapted = other::AbandonedStore::new(1, DISK_CAP_BYTES);
    let mut records = 0;
    for width in [0, 1, 65535, 65536, 65537, 524287, 524288, 524289, 1048577] {
        let mut e = make_entry(13, width, "");
        if width < 100000 {
            e.why.issued.input = Input::Studio(st::Op::Declare(vec![st::Scenario {
                name: "test".into(),
                host: "web".into(),
                url: "/".into(),
                prefix: (0..width).map(|_| st::Input::Back).collect(),
                fixture: vec![],
                reads: vec![],
                cached: None,
            }]));
        } else {
            // Place a multibyte scalar across the byte-page boundary.
            e.why.issued.input = Input::Other {
                kind: format!(
                    "{}🚂{}",
                    "a".repeat(524287 - e.why.issued.checkpoint.len()),
                    "b".repeat(width as usize - 524287)
                ),
            };
        }
        let previous = stock.ram_ring.front().copied();
        adapted.insert(other::Abandoned {
            capability: e.capability.clone(),
            why: e.why.clone(),
        });
        stock.insert(e);
        let expected = stock.get_ram(13, width).unwrap();
        let actual = adapted.get_ram(13, width).unwrap();
        assert_eq!(expected.capability, actual.capability);
        assert_eq!(expected.why, actual.why);
        assert!(std::ptr::eq(actual, adapted.get_ram(13, width).unwrap()));
        assert!(
            matches!(adapted.lookup_why(13, None), other::AbandonedLookup::Found(w) if *w==expected.why)
        );
        if let Some((t, g)) = previous {
            let a = stock.lookup_why(t, Some(g));
            let b = adapted.lookup_why(t, Some(g));
            match (a, b) {
                (AbandonedLookup::Found(left), other::AbandonedLookup::Found(right)) => {
                    assert_eq!(left, right)
                }
                other => panic!("page displacement {g}: {other:?}"),
            }
        }
        records += 1;
    }
    let mut item = ffi::SesArchivePages::default();
    let value = ffi::SesAbandoned {
        capability: 1,
        requested: u32::MAX,
        sequence: 7,
    };
    let lengths = [(1u64 << 32) + 123, (1u64 << 32) + 513];
    assert!(ffi::ses_archive_plan(value, lengths[0], lengths[1], &mut item).unwrap());
    let mut seed = 0x6136cf7e24b79d05u64;
    let mut probes = 0;
    for n in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let channel = n % 2;
        let span = [65536u64, 524288][channel];
        let len = lengths[channel];
        let at = match (n / 2) % 16 {
            0 => len,
            1 => len - 1,
            2 => 1 << 32,
            3 => u64::MAX,
            _ => seed % len,
        };
        let row = ffi::ses_archive_page(&item, channel as u32, at).unwrap();
        if at >= len {
            assert_eq!(row.page, 0, "{channel} {at}");
        } else {
            let first = at / span * span;
            let base = if channel == 0 {
                0
            } else {
                lengths[0].div_ceil(65536)
            };
            assert_eq!(
                (
                    row.first,
                    u64::from(row.page),
                    u64::from(row.size),
                    row.channel
                ),
                (
                    first,
                    base + at / span + 1,
                    span.min(len - first),
                    channel as u32
                ),
                "{channel} {at}"
            );
        }
        probes += 1;
    }
    println!("paged_records={records} logical_addresses={probes}");
}
