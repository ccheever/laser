fn generate<'a>(
    i: usize,
    x: u64,
    name: &'a str,
    state: &mut ReducerState,
    v: Value,
    _: Target,
) -> (u32, &'a str, Value) {
    let mut flags = [0; 2];
    let value = match i % 32 {
        0 => -0.0,
        1 => 100.,
        2 => 0.,
        3 => f64::NAN,
        4 => f64::INFINITY,
        5 => f64::NEG_INFINITY,
        6 => f64::from_bits(1),
        7 => -f64::from_bits(1),
        8 => f64::from_bits(0x7ff0_0000_0000_0051),
        _ => f64::from_bits(x),
    };
    let b = normalize_android_battery(value, i & 1 != 0, i & 2 != 0);
    let a = k::dev_battery(value, i & 1 != 0, i & 2 != 0, &mut flags).unwrap();
    assert_eq!(a.to_bits(), b.level.to_bits(), "{i} {value:?}");
    assert_eq!(flags, [b.charging as u8, b.low_power_mode as u8]);
    let info = StaticDeviceInfo {
        os: name.to_string(),
        arch: x.to_string(),
        logical_cpus: x as usize,
    };
    let mut dst = [0; 512];
    let n = k::dev_device_info_json(info.os.as_bytes(), info.arch.as_bytes(), x, &mut dst).unwrap();
    assert_eq!(
        native::device_info_json(&info).to_string().as_bytes(),
        &dst[..n as usize],
        "case {i} {info:?}"
    );
    state.session = v.clone();
    match i % 5 {
        0 => (1, "getInfo", v),
        1 => (1, "getNetwork", v),
        2 => (2, "network-change", v),
        3 => (2, name, v),
        _ => (1, name, v),
    }
}

use k::dev_publish;

fn native_regression() -> Value {
    let mut seed = 0x5e0da11u64;
    let mut expected = BTreeMap::new();
    let mut slots = vec![0; 9];
    let mut replies = Vec::new();
    let mut peak = 0;
    for i in 0..200_000 {
        let id = sample(&mut seed) % 50;
        if sample(&mut seed) & 1 == 0 {
            expected.insert(id, i);
            publish(&mut slots, &mut replies, id, i);
        } else {
            assert_eq!(take(&mut slots, &mut replies, id), expected.remove(&id));
        }
        assert_eq!(replies.len(), expected.len());
        assert_eq!(slots[0] as usize, replies.len());
        peak = peak.max(replies.len());
    }
    for (id, reply) in expected {
        assert_eq!(take(&mut slots, &mut replies, id), Some(reply));
    }
    assert!(replies.is_empty() && peak <= 50 && slots.len() <= 144);
    json!({"ops":200_000,"peak_replies":peak,"live_after_drain":replies.len(),"map_words":slots.len()})
}
