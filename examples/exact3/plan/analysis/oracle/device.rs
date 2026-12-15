use super::*;
use a::device::*;
pub fn harvest() {
    let mut f = Cases::new("device");
    let mut specs = vec![
        String::new(),
        "device.geolocation-approximate locationPurpose\ndevice.geolocation locationPurpose".into(),
        "\u{2003}device.device.camera\u{85}ok\r\ndevice.camera ok\n".into(),
        "device.push\ndevice.push\ndevice.notifications n".into(),
    ];
    for (i, d) in DEVICES.iter().enumerate() {
        let ent = d
            .ios_entitlement_values
            .iter()
            .flat_map(|(k, a)| std::iter::once(*k).chain(a.iter().copied()))
            .collect::<Vec<_>>()
            .join(";");
        let row = [
            d.name.into(),
            d.ios.join(";"),
            d.ios_flags.join(";"),
            d.android.join(";"),
            d.android_writes.join(";"),
            d.macos.join(";"),
            d.hardened.unwrap_or("").into(),
            d.macos_profile.join(";"),
            d.web.unwrap_or("").into(),
            d.policy.join(";"),
            d.ios_entitlements.join(";"),
            ent,
            d.companion.unwrap_or("").into(),
            d.tvos.to_string(),
            d.keeps_no_answers.to_string(),
            d.narrows.unwrap_or("").into(),
            d.conflicts.unwrap_or("").into(),
            d.purpose.to_string(),
            d.ios_modes.join(";"),
            d.ios_tasks.join(";"),
            d.needs.unwrap_or("").into(),
            d.android_services.join(";"),
            d.android_features.join(";"),
        ]
        .join("|");
        f.case(5, [i as u8], row);
        specs.push(format!(
            "device.{}{}",
            d.name,
            if d.purpose { " purpose" } else { "" }
        ));
    }
    for i in random().take(12) {
        specs.push(format!(
            "{}\n{}",
            specs[i as usize % 35 + 4],
            specs[(i >> 8) as usize % 35 + 4]
        ))
    }
    for c in [
        '\t', '\r', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{200a}', '\u{2028}', '\u{2029}',
        '\u{202f}', '\u{205f}', '\u{3000}', '\u{200b}', '\u{3001}', '\u{1681}',
    ] {
        let s = format!("{c}device.camera{c}ok{c}");
        f.case(1, &s, [is_device_line(&s) as u8]);
        f.case(3, &s, [keeps_no_answers(&s) as u8]);
    }
    specs.extend([
        "device.camera abc\\n".replace("\\n", "\u{3000}"),
        "device.camera 'x'".into(),
        "device.camera p\ndevice.camera p".into(),
        "device.no-grant \"literal\"\ndevice.camera bad bad".into(),
    ]);
    specs.extend(
        include!(concat!(env!("PA_WORK"), "/device_cases.rs"))
            .iter()
            .map(|s| s.to_string()),
    );
    for s in specs {
        let mut d = Vec::new();
        match device_grants(&s) {
            Ok(list) => {
                d.push(0);
                for g in list {
                    d.push(DEVICES.iter().position(|v| v == g.device).unwrap() as u8);
                    let at = if g.purpose.is_empty() {
                        s.find(&format!("device.{}", g.device.name)).unwrap()
                            + 7
                            + g.device.name.len()
                    } else {
                        g.purpose.as_ptr() as usize - s.as_ptr() as usize
                    };
                    d.extend(u32::try_from(at).unwrap().to_le_bytes());
                    d.extend((u32::try_from(g.purpose.len()).unwrap()).to_le_bytes());
                }
            }
            Err(errs) => {
                d.push(1);
                for e in errs {
                    put(&mut d, &e)
                }
            }
        }
        f.case(0, &s, d);
        f.case(1, &s, [is_device_line(&s) as u8]);
        f.case(3, &s, [keeps_no_answers(&s) as u8]);
        f.case(4, &s, permissions_policy(&s));
        for key in [
            "geolocation",
            "geolocation-approximate",
            "geolocation-background",
            "microphone",
            "camera",
            "?",
        ] {
            let mut input = vec![];
            put(&mut input, key);
            input.extend(s.as_bytes());
            f.case(2, input, [granted(&s, key) as u8])
        }
    }
}
