// Generate small records independently of the fixture capture. Compare
// classification, all six frame results and every time/launch value.
#[path = "admission.rs"]
mod original;
mod k {
    include!(env!("GM_ABI"));
}
use original::frame_bar::*;
fn same(record: &str) {
    let mut e = Evidence::default();
    for line in record.lines() {
        assert_eq!(e.row(line), k::gm_row(line.as_bytes()).unwrap(), "{line:?}");
    }
    let mut words = [0u64; 36];
    let mut errors = [0; 4096];
    let used = k::gm_evidence(record.as_bytes(), &mut words, &mut errors).unwrap() as usize;
    let mut offset = 0;
    for i in 0..6 {
        let at = i * 6;
        let size = words[at] as usize;
        match e.work(i / 2, i % 2) {
            Work::Unread(reason) => assert_eq!(
                reason.as_bytes(),
                &errors[offset..offset + size],
                "{record:?} {i}: {reason}"
            ),
            Work::Counted { .. } => panic!("small record counted"),
        }
        offset += size;
    }
    assert_eq!(offset, used);
    let mut v = [0; 102];
    let code = k::gm_readings(record.as_bytes(), &mut v).unwrap();
    let Ok((readings, loads)) = std::panic::catch_unwind(|| original::readings(record)) else {
        assert_ne!(code, 0, "accepted {record:?}");
        return;
    };
    assert_eq!(code, 0, "rejected {record:?}");
    for (i, pair) in readings.as_flattened().iter().enumerate() {
        let p = 3 * i;
        let x = (v[p] != 0).then(|| [v[p + 1], v[p + 2]]);
        assert_eq!(pair.map(|p| p.map(f64::to_bits)), x, "{record:?}");
    }
    let n = k::gm_loads(&v, &mut errors).unwrap() as usize;
    assert_eq!(
        std::str::from_utf8(&errors[..n])
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        loads
    );
    for (i, item) in original::launches(record).as_flattened().iter().enumerate() {
        let p = 45 + 4 * i;
        assert_eq!(
            item.map(|x| x.submission.to_bits()),
            (v[p] != 0).then_some(v[p + 1])
        );
        assert_eq!(
            item.and_then(|x| x.whole.map(|a| a.map(f64::to_bits))),
            (v[p] == 2).then_some([v[p + 2], v[p + 3]])
        );
    }
}
fn main() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if !p.location().unwrap().file().ends_with("admission.rs") {
            hook(p)
        }
    }));
    let mut seed = 0x12ac8u64;
    let mut total = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = seed >> 32;
        let proc = 1 + x % 3;
        let name = ["heavy", "steady", "unknown"][(seed % 3) as usize];
        let mode = ["cold", "warm", "wgpu"][(x % 3) as usize];
        let row = match i % 16 {
            0 => format!("launch {proc} {mode} - - {x}.0001"),
            1 => format!(
                "# counters\t{proc}\tcycles none: {x}\tinstructions opened\tperf_event_paranoid -1"
            ),
            2 => format!(
                "counted\t{proc}\t{name}\theld\tvulkan {x}.5,0,{seed}\twgpu 3,2,4\tblocks 24\tframes 100"
            ),
            3 => format!("held\t{proc}\t{name}\tnot read: {seed}\n# complete\t{proc}"),
            4 => format!("# block\t{proc}\t{name}\theld\twgpu\t{x}\t-"),
            5 => format!("launch\t{proc}\t{mode}\t1,0,2\t-\t{x}\t{seed}\t0"),
            6 => format!(
                "# cores\t{proc}\tallowed 0-{}\tcapacity 0,-,{x}\theld to 0",
                x % 9
            ),
            7 => format!("# complete\t{proc}\r\n# complete\t{proc}\t{x}"),
            8 => format!("\u{2003}held {proc} {name} {x}"),
            9 => format!(
                "frame {proc} steady 0,0,0 0,0,0 1,1,1 {x},0,{x} 0,0,0 0,0,0 1,0,1 2,0,3 0,0,0"
            ),
            10 => format!(
                "counted\t{proc}\t{name}\theld\tnone: {x}\nheld\t{proc}\t{name}\tnot read: {x}"
            ),
            11 => format!("# block\t{}\theavy\tfree\t-\t{x}", x % 6),
            12 => format!("launch\u{a0}{proc} {mode} - 40,2,3 +{x}e-7"),
            13 => format!(
                "# cores\t{proc}\tallowed 1-3\tclasses core 2-{} atom 1\theld to 1",
                x % 5
            ),
            14 => format!(
                "counted\t{proc}\theavy\tfree\tvulkan {seed}x,1,2\twgpu 3,2,4\tblocks -\tframes 1"
            ),
            _ => format!("# {seed}\n# complete\t{proc}\n# block\t{proc}\tsteady\theld\tother\t1"),
        };
        same(&row);
        total += 1;
    }
    println!("{total}");
}
