use exact_apple_stamp::plist::PlistOptions;
pub fn field(data: &mut Vec<u8>, tag: u8, s: &str) {
    data.push(tag);
    data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    data.extend(s.as_bytes());
}
pub fn info(o: &PlistOptions) -> (Vec<u8>, u32) {
    let mut d = Vec::new();
    let mut add = |tag, s: &str| field(&mut d, tag, s);
    add(1, &o.bundle_id);
    add(2, &o.executable_name);
    add(3, &o.bundle_name);
    if let Some(s) = &o.display_name {
        add(4, s);
    }
    add(5, &o.build_version);
    add(6, &o.short_version);
    for alt in &o.alternative_names {
        add(7, &alt.name);
        if let Some(s) = &alt.pronunciation {
            add(8, s);
        }
    }
    add(9, &o.minimum_os);
    for s in &o.authentication_schemes {
        add(11, s);
    }
    for s in &o.url_schemes {
        add(12, s);
    }
    if let Some(s) = &o.sdk {
        for (i, v) in [
            &s.name,
            &s.build,
            &s.platform_name,
            &s.platform_version,
            &s.xcode,
            &s.xcode_build,
        ]
        .iter()
        .enumerate()
        {
            add(13 + u8::try_from(i).unwrap(), v);
        }
    }
    for s in &o.orientations {
        add(19, s);
    }
    if let Some(s) = &o.user_interface_style {
        add(20, s);
    }
    if let Some(s) = &o.category {
        add(21, s);
    }
    for s in &o.query_schemes {
        add(22, s);
    }
    for s in &o.icon_files {
        add(23, s);
    }
    for s in &o.app_fonts {
        add(24, s);
    }
    if let Some(s) = &o.local_network_usage {
        add(25, s);
    }
    for (k, v) in &o.usage_descriptions {
        add(26, k);
        add(27, v);
    }
    let flags = (o.status_bar_hidden as u32)
        | ((o.multiple_scenes as u32) << 1)
        | ((o.allows_local_networking as u32) << 2)
        | ((o.allows_arbitrary_loads as u32) << 3)
        | ((o.high_refresh as u32) << 4)
        | ((o.game_mode as u32) << 5);
    (d, flags)
}
