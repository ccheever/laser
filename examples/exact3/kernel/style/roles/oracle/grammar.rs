include!("roles_reference.inc");
use laser_style as k;
struct Gen(u64);
impl Gen {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(2685821657736338717) as usize
    }
    fn pick<'a>(&mut self, a: &[&'a str]) -> &'a str {
        a[self.next() % a.len()]
    }
}
mod capture {
    use std::cell::RefCell;
    thread_local! { static CALLS:RefCell<Vec<(usize,usize)>>=const{RefCell::new(Vec::new())}; }
    fn parse_platform(text: &str) {
        CALLS.with(|v| v.borrow_mut().push((text.as_ptr() as usize, text.len())));
    }
    include!("scan.inc");
    pub fn compare(s: &[u8]) -> bool {
        if let Ok(text) = std::str::from_utf8(s) {
            intern_literals(text)
        }
        let mut p = 0;
        CALLS.with(|v| {
            for (ptr, n) in v.borrow_mut().drain(..) {
                let start = ptr - s.as_ptr() as usize;
                let actual = super::k::ks_platform_literal(s, p).unwrap();
                p = (start + n) as u32;
                assert_eq!(actual, start as u64 | ((p as u64) << 32), "literal {s:?}");
            }
        });
        assert_eq!(
            super::k::ks_platform_literal(s, p).unwrap(),
            0,
            "extra {s:?}"
        );
        p != 0
    }
}
fn candidate(s: &[u8]) -> Option<([u32; 9], String)> {
    let mut v = [u32::MAX; 9];
    let mut buf = vec![0; 15];
    let mut size = k::ks_parse_platform(s, &mut v, &mut buf).unwrap();
    if size == -1 {
        return None;
    }
    if size < -1 {
        buf.resize((-2 - size) as usize, 0);
        size = k::ks_parse_platform(s, &mut v, &mut buf).unwrap();
        assert_eq!(size, buf.len() as i64, "{s:?}");
    }
    let mut rows = [k::KsPlatformColor::default(); 1];
    let mut sizes = [0];
    let mut tags = [0];
    let mut bits = [0];
    let text = &buf[..size as usize];
    let mut cursor = 0;
    for (used, previous) in [(0, &[][..]), (1, &[][..]), (1, text)] {
        let answer = k::ks_roles_intern(
            &mut rows, &mut sizes, &mut tags, &mut bits, used, &v, text, cursor, previous,
        )
        .unwrap();
        assert_eq!(answer.bits, 0);
        if used == 1 && cursor == 0 {
            assert_eq!(answer.tag, 8);
            cursor = 1;
        } else {
            assert_eq!(answer.tag, 3);
        }
    }
    assert_eq!(sizes[0], size as u32);
    assert_eq!(
        [rows[0].ios, rows[0].macos, rows[0].web],
        [v[1], v[3], v[5]]
    );
    assert_eq!(tags[0], v[6]);
    assert_eq!(bits[0], u64::from(v[7]) | (u64::from(v[8]) << 32));
    for mac in [false, true] {
        let next = k::ks_roles_reference_next(&rows, 256, mac).unwrap();
        assert_eq!(
            next,
            if v[if mac { 3 } else { 1 }] == 0 {
                u32::MAX
            } else {
                256
            }
        );
    }
    let mut out = Vec::new();
    for j in [0, 2, 4] {
        out.extend_from_slice(&s[v[j] as usize..(v[j] + v[j + 1]) as usize]);
        v[j] = 0;
    }
    out.extend_from_slice(&buf[..size as usize]);
    Some((v, String::from_utf8(out).unwrap()))
}
fn main() {
    let mut g = Gen(46213);
    let n = 1_000_000;
    let mut good = [0; 7];
    let theme = r::Roles::new(vec![(r::role("CanvasText").unwrap(), V::Fixed(Color(0)))]);
    let _guard = r::bind(&theme);
    let whitespace = ["", " ", "\n", "\t", "\u{2003}", "\r\n", "\0"];
    let upper = ["A", "Z", "é", "a", "0", "9", "z", "_", "-", "", "冬", "."];
    for i in 0..n {
        let mut row = COLOR_ROLES[g.next() % COLOR_ROLES.len()];
        if i % 2 == 0 {
            row.name = g.pick(&[
                "",
                "A",
                "Z",
                "AccentColor",
                "LinkText",
                "aBC",
                "ABC",
                "ÄfooA",
                "iOS",
                "@tint",
                "@tint/50",
                "0X",
                "Canvas",
                "a-c",
                "foo🦀",
            ]);
            row.ios = g.pick(&["@tint", "@tint/50", "x", "@tin", ""])
        }
        let tag = g.next() as u8;
        let ws = g.pick(&whitespace);
        let e = g.pick(&whitespace);
        let name = g.pick(&[
            row.name,
            row.alias,
            "accent",
            "accent-text",
            "AccentColorText",
            "AccentColor",
            "CanvasText",
            "LinkText",
            "link",
            "symbol",
            "",
            row.ios,
        ]);
        let pre = g.pick(&[
            "var(--exact-",
            "VAR(--EXACT-",
            "var(--exact-accent,",
            "-exact-",
            "-EXACT-",
            "",
            "VaR(--exact-accent-text,",
        ]);
        let sep = g.pick(&[
            "",
            ")",
            ",",
            "()",
            "(,)",
            " ,x",
            ",red)",
            ",var(--exact-accent,AccentColor))",
            ")x",
            ",red",
            ";",
        ]);
        let mut role = format!("{ws}{pre}{name}{sep}{e}").into_bytes();
        if i % 7 == 0 {
            role = format!("{ws}{}{e}", row.name).into_bytes()
        }
        if i % 3 == 0 {
            role.make_ascii_uppercase()
        }
        let a = g.pick(&upper);
        let b = g.pick(&upper);
        let c = g.pick(&["named:", "named:abc", "Named:", "", "label", "a3", "z"]);
        let d = g.pick(&["Color", "", "Color ", "cOlor", "/abc-_.", "颜色"]);
        let mut native = format!("{c}{a}{b}{d}").into_bytes();
        let open = g.pick(&[
            "-exact-platform-color(",
            "-exact-platform-color(",
            "-exact-platform-color(",
            "-Exact-platform-color(",
            "",
        ]);
        let arg = g.pick(&[
            "",
            "ios aColor,",
            "macos zColor,",
            "ios named:Name,",
            "web a(b,c),",
            "web red,",
            "ios\nxColor,",
            "ios\u{a0}labelColor,",
            "ios,",
            "web ;,",
            "web {},",
            "ios aColor,ios zColor,",
            "ios labelColor,macos named:A,web f(a,b),",
            "web ),",
            "macos ZColor,",
        ]);
        let fallback = g.pick(&[
            "red",
            "blue",
            "#aBcD",
            "#ab",
            "transparent",
            "rgb(1,2,3)",
            "light-dark(red,blue)",
            "light-dark(#abc,rgb(1,2,3))",
            "light-dark((),red)",
            "light-dark(,x)",
            "",
            "unknown",
        ]);
        let close = g.pick(&[")", ")", ")", "", "))", ",blue)"]);
        let mut plat = format!("{ws}{open}{ws}{arg}{e}{fallback}{ws}{close}{e}").into_bytes();
        if i % 17 == 0 {
            plat = format!("-exact-platform-color({arg}{fallback})").into_bytes()
        }
        if i % 100_000 == 0 {
            let deep = format!(
                "-exact-platform-color(web {}x{},red)",
                "(".repeat(8192),
                ")".repeat(8192)
            );
            plat = deep.as_bytes().to_vec();
        }
        let mut literal = role.clone();
        literal.extend(&plat);
        if i % 3 == 0 {
            literal
                .extend_from_slice(b"-exact-platform-color(foo)-exact-platform-color(rgb(1,2,3))")
        }
        if i % 13 == 0 {
            for text in [&mut role, &mut native, &mut plat, &mut literal] {
                let j = g.next() % (text.len() + 1);
                text.insert(j, tag);
            }
        }
        let selector = [
            "color-scheme:light",
            "color-scheme:dark",
            "color-scheme:ligh",
            "Color-Scheme:dark",
            "",
        ][i % 5];
        let mut class = format!("{ws}{name}{selector}{e}").into_bytes();
        if i % 16 == 1 {
            class.insert(i % (class.len() + 1), tag);
        }
        let mut css = [0u8; 128];
        let count = k::ks_style_roles_scheme_classes(&class, 1, true, false, &mut css).unwrap();
        if let Ok(text) = std::str::from_utf8(&class) {
            let want = r::scheme_classes(&[text.to_string()]);
            let at = usize::try_from(count).unwrap();
            let end =
                k::ks_style_roles_scheme_classes(&[], 0, true, at > 0, &mut css[at..]).unwrap();
            assert_eq!(
                &css[..at + end as usize],
                want.as_bytes(),
                "class {i} {class:?}"
            );
        } else {
            assert_eq!(count, -1, "class {i} {class:?}");
        }
        let expected = std::str::from_utf8(&role).ok().and_then(r::role);
        let actual = k::ks_role(&role).unwrap();
        assert_eq!(actual, expected.map_or(256, u32::from), "role {i} {role:?}");
        let ok = std::str::from_utf8(&native).is_ok_and(r::native_name_ok);
        assert_eq!(
            k::ks_native_name_ok(&native).unwrap(),
            ok,
            "native {i} {native:?}"
        );
        let split = native.len().min(6 + i % 10);
        let (prefix, suffix) = native.split_at(split);
        let head = &native[..native.len().min(6)];
        let tail = &native[native.len().saturating_sub(5)..];
        let segmented = k::ks_roles_native_chunk(prefix, head, tail, true, suffix.is_empty())
            .unwrap()
            && (suffix.is_empty()
                || k::ks_roles_native_chunk(suffix, head, tail, false, true).unwrap());
        assert_eq!(segmented, ok, "split native {i} {native:?}");
        let result = std::str::from_utf8(&plat).ok().and_then(platform);
        assert_eq!(candidate(&plat), result, "platform {i} {plat:?}");
        let matched = capture::compare(&literal);
        let flags = k::ks_role_flags(
            row.name.as_bytes(),
            row.ios.as_bytes(),
            row.macos.as_bytes(),
        )
        .unwrap();
        assert_eq!(flags & 1 != 0, r::is_css_system(&row), "{row:?}");
        assert_eq!(flags & 2 != 0, r::web_accent(&row), "{row:?}");
        let property = r::theme_property(&row);
        let mut buf = vec![0; property.len()];
        assert_eq!(
            k::ks_theme_property(row.name.as_bytes(), &mut buf).unwrap(),
            buf.len() as u64,
            "{row:?}"
        );
        assert_eq!(buf, property.as_bytes(), "{row:?}");
        let split = row.name.floor_char_boundary(row.name.len().min(11 + i % 5));
        let (a, b) = row.name.split_at(split);
        let lead = row.name.as_bytes().first().copied().unwrap_or(0);
        buf.fill(0);
        let mut size = k::ks_roles_property_chunk(a.as_bytes(), lead, true, b.is_empty(), &mut buf)
            .unwrap() as usize;
        if !b.is_empty() {
            size += k::ks_roles_property_chunk(b.as_bytes(), lead, false, true, &mut buf[size..])
                .unwrap() as usize;
        }
        assert_eq!(
            &buf[..size],
            property.as_bytes(),
            "split property {i} {row:?}"
        );
        for (v, b) in good.iter_mut().zip([
            expected.is_some(),
            ok,
            result.is_some(),
            matched,
            r::web_accent(&row),
            r::is_css_system(&row),
            count > 0,
        ]) {
            *v += b as usize
        }
    }
    let mut sessions = Gen(0x524f4c45);
    for _ in 0..n {
        session_sample(&mut sessions);
    }
    let mut paint = Gen(0x5041494e54);
    for _ in 0..n {
        paint_sample(&mut paint);
    }
    println!("{n} {good:?}")
}

fn session_sample(g: &mut Gen) {
    fn row(g: &mut Gen) -> (u8, V) {
        let a = g.next() as u32;
        let b = g.next() as u32;
        let id = match a % 5 {
            0 => a as u8,
            1 => 0,
            _ => (b % 44) as u8,
        };
        let value = match (a >> 8) % 5 {
            0 => V::Fixed(Color(b)),
            1 => V::Role(id),
            2 => V::Role((a >> 16) as u8),
            3 => V::LightDark(Color(a), Color(b)),
            _ => V::Moving([a as i16, (a >> 16) as i16, b as i16], (b >> 16) as u8),
        };
        (id, value)
    }
    let batch = [row(g), row(g), row(g), row(g), row(g), row(g)];
    let initial = &batch[..g.next() % 4];
    let edits = &batch[3..3 + g.next() % 4];
    let roles = r::Roles::new(initial.to_vec());
    let mut prior = ([0; 6], [0; 6], [0; 6], 0);
    for (creating, input) in [(true, initial), (false, edits)] {
        if !creating {
            roles.set(input);
        }
        let mut changes = [k::KsRoleChange::default(); 3];
        for (dst, &(id, value)) in changes.iter_mut().zip(input) {
            let (tag, bits) = raw(Some(value));
            *dst = k::KsRoleChange {
                id: id.into(),
                value: k::KsPackedColor { tag, bits },
            };
        }
        let (old, oldtags, oldbits, n) = prior;
        let size = n + input.len();
        let mut keys = [0; 6];
        let mut tags = [0; 6];
        let mut bits = [0; 6];
        let state = k::ks_roles_apply(
            &old[..n],
            &oldtags[..n],
            &oldbits[..n],
            &changes[..input.len()],
            creating,
            &mut [0; 6][..size],
            &mut [0; 6][..size],
            &mut [0; 6][..size],
            &mut [0; 6][..size],
            &mut [0; 6],
            &mut keys,
            &mut tags,
            &mut bits,
            &mut [0; 6],
        )
        .unwrap();
        let expected = roles.overrides();
        assert_eq!(
            (state.first, state.count, state.kept),
            (0, expected.len() as u32, 0)
        );
        for (i, &(id, value)) in expected.iter().enumerate() {
            assert_eq!(keys[i] as u8, id);
            assert_eq!((tags[i], bits[i]), raw(Some(value)));
        }
        prior = (keys, tags, bits, expected.len());
    }
}

fn raw(c: Option<V>) -> (u32, u64) {
    match c {
        None => (7, 0),
        Some(V::Fixed(c)) => (0, c.0.into()),
        Some(V::LightDark(a, b)) => (1, a.0 as u64 | (b.0 as u64) << 32),
        Some(V::Role(i)) => (2, i.into()),
        Some(V::Platform(i)) => (3, i.into()),
        Some(V::Wide(i)) => (4, i.into()),
        Some(V::Moving([a, b, c], d)) => (
            5,
            a as u16 as u64 | (b as u16 as u64) << 16 | (c as u16 as u64) << 32 | (d as u64) << 48,
        ),
        Some(V::Profiled(i)) => (6, i.into()),
    }
}

// Compare the linked resolver on a bound role, with all raw moving
// lanes and both appearances. The reference keeps its original bodies.
fn paint_sample(g: &mut Gen) {
    let x = g.next() as u64;
    let value = match x % 3 {
        0 => V::Fixed(Color(x as u32)),
        1 => V::LightDark(Color(x as u32), Color((x >> 32) as u32)),
        _ => V::Moving(
            [x as i16, (x >> 16) as i16, (x >> 32) as i16],
            (x >> 48) as u8,
        ),
    };
    let v = V::Role(0);
    let owner = r::Roles::new(vec![(0, value)]);
    let _guard = r::bind(&owner);
    let (tag, bits) = raw(Some(value));
    let mut rows = [k::KsPaintRow::default()];
    assert!(k::ks_roles_layers(&[65536], &[tag], &[bits], &mut rows).unwrap());
    let root = k::KsPackedColor { tag: 2, bits: 0 };
    let fallback = k::ks_roles_clip(root, &rows, false).unwrap();
    assert_eq!((fallback.tag, fallback.bits), raw(Some(v.fallback())));
    let dark = x >> 63 != 0;
    assert_eq!(
        k::ks_roles_sample(root, &rows, dark, false).unwrap(),
        v.resolve(dark).0
    );
}
