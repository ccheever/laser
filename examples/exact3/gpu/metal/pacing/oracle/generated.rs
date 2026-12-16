// Exercise the diagnostic supplied by LinkThread::start as an owned
// UTF-8 String. This boundary never receives malformed byte strings.
mod candidate {
    include!("abi/gm_pacing_device.rs");
}
fn generated() {
    let mut rng = 0x4b091283u32;
    let mut next = || {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        rng as usize
    };
    let marker = "replace the layer";
    ffi::CLASSES.set((true, false));
    let mut d = device(Paced::Off("old"), true);
    let mut cases = 0;
    let mut refused = 0;
    for i in 0..1_000_000 {
        let mut text = String::new();
        for _ in 0..(next() % 67) {
            text.push(char::from_u32((next() % 0x110000) as u32).unwrap_or('\u{fffd}'));
        }
        let n = next() % marker.len();
        match i % 6 {
            0 => text.insert_str(0, marker),
            1 => text.push_str(marker),
            2 => text.push_str(&marker[..n]),
            3 => text.push_str(&marker[n..]),
            4 => text.push_str("replace the laye\nreplace the layer\0"),
            _ => text.push_str("REPLACE THE LAYER"),
        }
        ffi::FAILURE.set(Some(text.clone()));
        let error = d.pace_metal_layer(5, None).unwrap_err();
        assert_eq!(error, text);
        let quarantined = matches!(d.layers[&5].pacing, Paced::Undetached(_));
        assert_eq!(
            candidate::gm_pacing_quarantine(text.as_bytes()).unwrap(),
            quarantined,
            "case {i} with {text:?}"
        );
        refused += u32::from(quarantined);
        cases += 1;
        d.layers.get_mut(&5).unwrap().pacing = Paced::Off("old");
    }
    println!("{{\"cases\":{cases},\"quarantined\":{refused}}}");
}
