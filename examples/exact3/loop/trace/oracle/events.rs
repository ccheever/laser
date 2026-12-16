// In the scratch reference only, replay the exact event loop from
// Capture::finish without performing a million filesystem traversals.
#[derive(Default)]
struct Answers {
    slots: Option<usize>,
    simctl: Option<Vec<String>>,
}
#[derive(Default)]
struct Events {
    row: Answers,
}
impl Events {
    fn observe(&mut self, events: &str, reserved: Option<usize>) {
        use std::collections::BTreeSet;
        // ORIGINAL_EVENT_LOOP
    }
}

fn check_events() {
    let mut original = Events::default();
    let verbs = ["boot", "shutdown", "delete", "list", "", "boot\t", "β"];
    let devices = ["", "A", "B", "B X", "\u{0}x", "苹果", " A", "C\r"];
    let ends = ["\n", "\r\n", "\n", "\r", "", "\n"];
    let mut seed = 0x5ba321ff_u32;
    let mut next = |len: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % len
    };
    let mut out = [0u64; 32];
    let mut input = String::new();
    let mut refused = 0;
    for i in 0..1_000_000 {
        input.clear();
        for _ in 0..next(16) {
            input.push_str(verbs[next(verbs.len())]);
            if next(5) != 0 {
                input.push(' ');
            }
            input.push_str(devices[next(devices.len())]);
            input.push_str(ends[next(ends.len())]);
        }
        let reserved = match next(4) {
            0 => None,
            1 => Some(0),
            2 => Some(usize::MAX),
            _ => Some(next(5)),
        };
        let mut bytes = input.as_bytes().to_vec();
        if i % 16 == 0 {
            bytes.push((i / 16) as u8);
        }
        let valid = k::lo_trace_events(
            &bytes,
            reserved.is_some(),
            reserved.unwrap_or(0) as u64,
            &mut out,
        )
        .unwrap();
        let parsed = std::str::from_utf8(&bytes);
        assert_eq!(valid, parsed.is_ok(), "event {i} {bytes:?}");
        let Ok(text) = parsed else {
            refused += 1;
            continue;
        };
        original.observe(text, reserved);
        let actual = (out[0] == 1).then_some(out[1] as usize);
        assert_eq!(
            actual, original.row.slots,
            "event {i} {text:?} {reserved:?}"
        );
        let names: Option<Vec<_>> = (out[2] != 0).then(|| {
            out[3..3 + out[2] as usize]
                .iter()
                .map(|word| {
                    let start = (word >> 32) as usize;
                    text[start..start + (*word as u32 as usize)].to_owned()
                })
                .collect()
        });
        assert_eq!(names, original.row.simctl, "event {i} {text:?}");
    }
    eprintln!("events {} accepted {refused} refused", 1_000_000 - refused);
}
