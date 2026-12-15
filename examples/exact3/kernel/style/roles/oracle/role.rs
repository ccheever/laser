use laser_style as k;
fn flags(r: &ColorRole) -> u32 {
    k::ks_role_flags(r.name.as_bytes(), r.ios.as_bytes(), r.macos.as_bytes()).unwrap()
}
pub fn role(text: &str) -> Option<u8> {
    u8::try_from(k::ks_role(text.as_bytes()).unwrap()).ok()
}
pub fn is_css_system(role: &ColorRole) -> bool {
    flags(role) & 1 != 0
}
pub fn web_accent(r: &ColorRole) -> bool {
    flags(r) & 2 != 0
}
pub fn follows_accent(id: u8, macos: bool) -> bool {
    role_of(id).is_some_and(|r| flags(r) & (4 << u32::from(macos)) != 0)
}
pub fn is_tint_role(id: u8) -> bool {
    role_of(id).is_some_and(|r| flags(r) & 16 != 0)
}
pub fn role_pair(id: u8, column: Column) -> ColorValue {
    let v = k::ks_role_pair(id.into(), column == Column::Neutral).unwrap();
    if role_of(id).is_none() {
        return ColorValue::Fixed(Color::TRANSPARENT);
    }
    ColorValue::LightDark(Color(v as u32), Color((v >> 32) as u32))
}
pub fn theme_property(role: &ColorRole) -> String {
    let mut dst = vec![0; 8 + 2 * role.name.len()];
    let len = k::ks_theme_property(role.name.as_bytes(), &mut dst).unwrap();
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
#[track_caller]
pub fn overridden(id: u8) -> Option<ColorValue> {
    let bindings = bound().overrides();
    let packed = session::keys(&bindings);
    let index = k::ks_roles_override(&packed, id.into()).unwrap();
    bindings.get(index as usize).map(|x| x.1)
}
pub fn native_name_ok(name: &str) -> bool {
    k::ks_native_name_ok(name.as_bytes()).unwrap()
}
pub fn intern_literals(text: &str) {
    let mut at = 0;
    loop {
        let range = k::ks_platform_literal(text.as_bytes(), at).unwrap();
        if range == 0 {
            break;
        }
        at = (range >> 32) as u32;
        parse_platform(&text[range as u32 as usize..at as usize]);
    }
}
pub fn parse_platform(text: &str) -> Option<ColorValue> {
    let mut v = [0; 9];
    let canonical =
        Color::k_css(|dst| k::ks_parse_platform(text.as_bytes(), &mut v, dst).unwrap())?;
    let name = |i: usize| {
        (v[i + 1] != 0).then(|| Box::<str>::from(&text[v[i] as usize..(v[i] + v[i + 1]) as usize]))
    };
    let fallback = match v[6] {
        0 => ColorValue::Fixed(Color(v[7])),
        1 => ColorValue::LightDark(Color(v[7]), Color(v[8])),
        _ => unreachable!(),
    };
    let mut table = PLATFORM.lock().ok()?;
    let found = table
        .iter()
        .position(|p| p.text == canonical)
        .unwrap_or(table.len());
    let slot = k::ks_platform_slot(table.len() as u32, found as u32).unwrap();
    if slot == u32::MAX {
        return Some(fallback);
    }
    if slot as usize == table.len() {
        table.push(Arc::new(PlatformColor {
            ios: name(0),
            macos: name(2),
            web: name(4),
            fallback,
            text: canonical,
        }));
    }
    Some(ColorValue::Platform(slot as u16))
}
