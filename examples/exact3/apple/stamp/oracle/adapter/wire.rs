pub fn gesture(plan: &exact_plan::Plan) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let nodes = plan
        .nodes
        .iter()
        .map(|n| exact_apple_stamp::gesture::has_gesture(plan, &n) as u8)
        .collect();
    let events = plan.handlers.iter().map(|h| h.event as u8).collect();
    let bindings = plan
        .bindings
        .iter()
        .flat_map(|b| {
            let [lo, hi] = b.id.to_le_bytes();
            [b.kind as u8, lo, hi]
        })
        .collect();
    (nodes, events, bindings)
}

use exact_apple_stamp::plist::{EntitlementsOptions, PlistOptions};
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
            add(13 + i as u8, v);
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
pub fn ent(o: &EntitlementsOptions) -> Vec<u8> {
    let mut d = Vec::new();
    for s in &o.associated_domains {
        field(&mut d, 1, s);
    }
    for s in &o.keychain_access_groups {
        field(&mut d, 2, s);
    }
    d
}
pub fn ids(hosts: &[exact_apple_stamp::host_manifest::HostTemplate]) -> Vec<u8> {
    let mut d = Vec::new();
    for h in hosts {
        d.extend(u32::try_from(h.id.len()).unwrap().to_le_bytes());
        d.extend(h.id.as_bytes());
    }
    d
}

pub fn icons(p: &exact_plan::Plan) -> Vec<(&str, &str, &str, &str)> {
    let s = |id: exact_plan::StrId| p.strings.get(id.0 as usize).unwrap_or("");
    p.icons
        .iter()
        .map(|r| (s(r.sf), s(r.svg), s(r.path.raw_for_icon()), s(r.view_box)))
        .collect()
}
pub fn privacy(
    grants: &[&str],
    host: &[exact_apple_stamp::host_manifest::RequiredPrivacyApi],
) -> Vec<u8> {
    let mut d = vec![];
    for g in grants {
        field(&mut d, 1, g);
    }
    for api in host {
        field(&mut d, 2, &api.category);
        for r in &api.reasons {
            field(&mut d, 3, r);
        }
    }
    d
}
pub fn grants(p: &exact_plan::Plan) -> (Vec<u8>, Vec<u8>, bool) {
    let mut d = vec![];
    for f in &p.fetches {
        field(&mut d, 1, p.str(f.origin));
    }
    for m in &p.modules {
        field(&mut d, 2, p.str(m.package));
    }
    (
        d,
        p.slots.iter().map(|s| s.persist as u8).collect(),
        exact_core_plan::clipboard_writer_required(p),
    )
}

pub fn candidates(plan: &exact_plan::Plan) -> Vec<u8> {
    let mut d = vec![];
    for (sf, name, path, bounds) in icons(plan) {
        field(&mut d, 1, name);
        field(&mut d, 2, path);
        field(&mut d, 3, bounds);
        field(&mut d, 4, sf);
    }
    d
}
