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
    println!("{n} {good:?}")
}
