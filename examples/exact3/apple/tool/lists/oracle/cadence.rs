// Build actual XCTest log lines around the timing observations, including
// noise before the case and a following case that must end the scan.
fn cadence() {
    let run = |times: &[u32]| {
        let mut log = String::from("noise\nTest Case '-[Observe.Flick testFlicksRelease]' started.\n");
        for (i, &cs) in times.iter().enumerate() {
            let op = if i % 2 == 0 { "Synthesize event" } else { "Wait for app to idle" };
            log.push_str(&format!(" t = {}.{:02}s {op}\n", cs / 100, cs % 100));
        }
        log.push_str("Test Case 'next'\n t = 0.00s Synthesize event\n");
        let answer = match std::panic::catch_unwind(|| check_flick_cadence(&log)) {
            Ok(Ok(())) => 0,
            Ok(Err(err)) => panic!("unexpected parse error {err}"),
            Err(err) => {
                let msg = err.downcast_ref::<String>().map(String::as_str)
                    .or_else(|| err.downcast_ref::<&str>().copied()).unwrap();
                ["ended before", "final flick", "time every flick", "every flick touch-down"]
                    .iter().position(|s| msg.contains(s)).expect(msg) + 1
            }
        };
        println!("[\"cadence\",{times:?},{answer}]");
    };
    let mut cs: Vec<_> = (0..11).flat_map(|i| [i * 425, i * 425 + 10]).collect();
    for n in [0, 1, 18, 19, 20, 21, 22] { run(&cs[..n]); }
    for first in [0, 1, 10, 74, 75, 76, 426] {
        cs[1] = first;
        run(&cs[..20]);
    }
    cs[1] = 10;
    for last in [3824, 3825, 3999, 4000, 4001] {
        cs[19] = last;
        run(&cs[..20]);
    }
    let mut seed = 1245u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let p = 2 * ((seed >> 16) % 10) as usize;
        let mut sample = cs[..20].to_vec();
        sample[19] = 3835;
        sample[p + 1] = sample[p] + seed % 100;
        run(&sample);
    }
}
