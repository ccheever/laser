use laser_style as k;
fn flags(r: &ColorRole) -> u32 {
    // The longest equality test is 11 ASCII bytes and all prefix
    // tests are shorter. Lend at least 12 bytes of longer UTF-8 strings.
    fn prefix(s: &str) -> &[u8] {
        &s.as_bytes()[..s.floor_char_boundary(s.len().min(16))]
    }
    k::ks_role_flags(prefix(r.name), prefix(r.ios), prefix(r.macos)).unwrap()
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
pub fn theme_property(role: &ColorRole) -> String {
    let mut result = Vec::new();
    let mut rest = role.name;
    let lead = rest.as_bytes().first().copied().unwrap_or(0);
    let mut first = true;
    loop {
        let n = rest.floor_char_boundary(rest.len().min(65536));
        let (part, next) = rest.split_at(n);
        let old = result.len();
        result.resize(old + 8 + 2 * n, 0);
        let written = k::ks_roles_property_chunk(
            part.as_bytes(),
            lead,
            first,
            next.is_empty(),
            &mut result[old..],
        )
        .unwrap();
        result.truncate(old + written as usize);
        if next.is_empty() {
            return String::from_utf8(result).unwrap();
        }
        first = false;
        rest = next;
    }
}
#[track_caller]
pub fn overridden(id: u8) -> Option<ColorValue> {
    let owner = bound();
    let s = owner.0.borrow();
    unpack(k::ks_style_roles_overridden(&s.keys, &s.tags, &s.bits, id.into()).unwrap())
}
pub fn native_name_ok(name: &str) -> bool {
    let bytes = name.as_bytes();
    let mut rest = bytes;
    loop {
        let (part, next) = rest.split_at(rest.len().min(65536));
        if !k::ks_roles_native_chunk(
            part,
            &bytes[..bytes.len().min(6)],
            &bytes[bytes.len().saturating_sub(5)..],
            rest.len() == bytes.len(),
            next.is_empty(),
        )
        .unwrap()
        {
            return false;
        }
        if next.is_empty() {
            return true;
        }
        rest = next;
    }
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
        write_css(|dst| k::ks_roles_parse_platform(text.as_bytes(), &mut v, dst).unwrap())?;
    let mut registry = PLATFORM.lock().ok()?;
    let (handles, rows, lengths, tags, bits) = &mut *registry;
    let mut cursor = 0;
    let mut previous = "";
    loop {
        let result = k::ks_roles_intern(
            rows,
            lengths,
            tags,
            bits,
            handles.len() as u32,
            &v,
            canonical.as_bytes(),
            cursor,
            previous.as_bytes(),
        )
        .unwrap();
        if result.tag == 8 {
            let slot = result.bits as usize;
            previous = &handles[slot].text;
            cursor = slot as u32 + 1;
            continue;
        }
        if result.tag == 3 && result.bits == handles.len() as u64 {
            let row = rows[result.bits as usize];
            let name = |start: u32, len: u32| {
                (len != 0).then(|| Box::<str>::from(&text[start as usize..(start + len) as usize]))
            };
            let fallback = k::ks_roles_overrides(tags, bits, row.fallback).unwrap();
            handles.push(Arc::new(PlatformColor {
                ios: name(v[0], row.ios),
                macos: name(v[2], row.macos),
                web: name(v[4], row.web),
                fallback: unpack(fallback).unwrap(),
                text: canonical,
            }));
        }
        return unpack(result);
    }
}
