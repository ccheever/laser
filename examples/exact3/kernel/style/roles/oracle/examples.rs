include!("roles_reference.inc");
fn emit(mode: u32, s: &[u8], t: &[u8], v: &[u64]) {
    print!("roles ");
    let mut words = [0; 9];
    words[..v.len()].copy_from_slice(v);
    for b in [mode, s.len() as u32, t.len() as u32]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .chain(words.into_iter().flat_map(u64::to_le_bytes))
        .chain(s.iter().chain(t).copied())
    {
        print!("{b:02x}")
    }
    println!()
}
fn role(s: &str) {
    emit(
        0,
        s.as_bytes(),
        &[],
        &[
            r::role(s).map_or(256, u64::from),
            r::native_name_ok(s) as u64,
        ],
    );
}
fn pair(id: u8, col: r::Column) -> u64 {
    let (_, a, b) = unpack(r::role_pair(id, col));
    a as u64 | ((b as u64) << 32)
}
fn make(x: u32) -> V {
    if let Ok(id) = u8::try_from(x) {
        V::Role(id)
    } else {
        V::Fixed(Color(x))
    }
}
fn code(c: V) -> u32 {
    match c {
        V::Role(id) => id.into(),
        V::Fixed(c) => c.0,
        _ => unreachable!(),
    }
}
fn session(before: &[(u8, u32)], edits: &[(u8, u32)], id: u8) {
    let build = |a: &[(u8, u32)]| a.iter().map(|&(i, x)| (i, make(x))).collect::<Vec<_>>();
    let owner = r::Roles::new(build(before));
    let _scope = r::bind(&owner);
    let mut input = if edits.is_empty() {
        build(before)
    } else {
        owner.overrides()
    };
    let initial = input.len();
    if !edits.is_empty() {
        let changes = build(edits);
        owner.set(&changes);
        input.extend(changes)
    }
    let packed = |v: Vec<(u8, V)>| {
        v.into_iter()
            .flat_map(|(i, x)| ((code(x) << 8) | i as u32).to_le_bytes())
            .collect::<Vec<_>>()
    };
    emit(
        3,
        &packed(input),
        &packed(owner.overrides()),
        &[
            initial as u64,
            id.into(),
            r::overridden(id).map_or(u64::MAX, |c| code(c).into()),
            r::reported_generation(),
            owner.generation(),
            r::generation(),
        ],
    )
}
fn main() {
    for (i, row) in COLOR_ROLES.iter().enumerate() {
        let id = i as u8;
        let name = row.name;
        for s in [
            name.to_string(),
            row.alias.to_string(),
            format!("\u{a0}{} ", name.to_ascii_uppercase()),
            format!("-EXACT-{name}"),
            format!("var(--exact-{name},red)"),
            format!("var(--exact-{name})"),
            format!("var(--exact-accent, {name})"),
            format!("var(--exact-{name}"),
            row.ios.to_string(),
            row.macos.to_string(),
        ] {
            role(&s)
        }
        let bits = r::is_css_system(row) as u64
            + 2 * r::web_accent(row) as u64
            + 4 * r::follows_accent(id, false) as u64
            + 8 * r::follows_accent(id, true) as u64
            + 16 * r::is_tint_role(id) as u64;
        emit(
            1,
            name.as_bytes(),
            r::theme_property(row).as_bytes(),
            &[
                id.into(),
                bits,
                pair(id, r::Column::Apple),
                pair(id, r::Column::Neutral),
            ],
        );
    }
    for id in [COLOR_ROLES.len() as u8, 255] {
        emit(
            4,
            &[],
            &[],
            &[
                id.into(),
                pair(id, r::Column::Apple),
                pair(id, r::Column::Neutral),
            ],
        )
    }
    for s in [
        "",
        "AColor",
        "aColor",
        "a0Color",
        "z9Color",
        "Color",
        "a:Color",
        "a_colorColor",
        "aColour",
        "abcCOLOR",
        "named:",
        "named: ",
        "named:aAZz09-_./ ",
        "named:@",
        "named::",
        "named:[",
        "named:`",
        "named:{",
        "named:é",
        "named:\n",
        "Named:a",
        "var(--exact-accent,)",
        "var(--exact-accent,LinkText)",
        "var(--exact-accent,Canvas)",
        "var(--exact-accent,AccentColor)",
        "var(--exact-accent-text,AccentColorText)",
        " var(--Exact-accent-TEXT,\u{2003}AccentColorText) ",
        "var(--exact-accent-text,AccentColorText)x",
        "VAR(--exact-accent- text,accentcolortext)",
        "var(--exact-accent-teXt,accentcolorteXt",
        "var(--exact-accent-text,accentcolortexté)",
        "-exact-",
        "var(--exact-)",
        "var(--exact-,",
        "var(--exact-LinkText)",
        "\tvar(--exact-aCcent, var(--exact-LinkText)) ",
    ] {
        role(s)
    }
    for lit in [
        "bad",
        "-exact-platform-color(",
        "-exact-platform-color(red",
        " xx -exact-platform-color(rgb(2,4,6)) yy -exact-platform-color(blue)",
        "-exact-platform-color(green)",
        "x-exact-platform-color(web f(),red)-exact-platform-color(",
    ] {
        let mut count = 0;
        while r::platform(count).is_some() {
            assert!(count < 1024);
            count += 1
        }
        r::intern_literals(lit);
        let calls = match count {
            0 if lit.starts_with(" xx") => vec![
                "-exact-platform-color(rgb(2,4,6))",
                "-exact-platform-color(blue)",
            ],
            _ if lit.contains("green") => vec![lit],
            _ if lit.starts_with("x-") => vec!["-exact-platform-color(web f(),red)"],
            _ => vec![],
        };
        let mut t = vec![];
        let mut at = 0;
        for (i, s) in calls.iter().enumerate() {
            let p = r::platform(count + i as u16).unwrap();
            assert_eq!(
                Some(V::Platform(count + i as u16)),
                r::parse_platform(s),
                "{p:?}"
            );
            let a = at + lit[at..].find(s).unwrap();
            at = a + s.len();
            t.extend_from_slice(&(a as u32).to_le_bytes());
            t.extend_from_slice(&(at as u32).to_le_bytes());
        }
        assert!(r::platform(count + (t.len() / 8) as u16).is_none());
        emit(5, lit.as_bytes(), &t, &[]);
    }
    let mut cases=vec!["".to_string()," -exact-platform-color( macos\tlabelColor, web\u{a0}a(b,c), ios named:Red blue, light-dark( rgb(255, 1, 2), #0000 ) ) \n".to_string(),format!("-exact-platform-color(web {}, red)","a".repeat(380))];
    for part in [
        "red",
        "#abcd",
        "#0000",
        "",
        " ",
        "blue)",
        "(red",
        "light-dark()",
        "light-dark(,)",
        "light-dark(blue, no)",
        "light-dark(no,red)",
        "light-dark(black,white)",
        "web red, red",
        "web,red",
        "web ;,red",
        "web {,red",
        "web },red",
        "web a),red",
        "web a,web b,red",
        "web 色,blue",
        "ios aColor,#abc",
        "ios named:A,red",
        "ios ABC,red",
        "macos zColor,red",
        "macos aColor, macos bColor, red",
        "ios aColor,ios aColor,red",
        "foo aColor,red",
        "WEB red,blue",
        "ios  ,red",
        "ios,red",
        "web x,ios aColor,macos zColor,light-dark(#000,#fff)",
    ] {
        cases.push(format!("-exact-platform-color({part})"))
    }
    cases.extend(
        [
            "-exact-platform-color(",
            "-exact-platform-color(red",
            "-EXACT-platform-color(red)",
            "-exact-platform-color(red)x",
        ]
        .map(str::to_owned),
    );
    for s in cases {
        match platform(&s) {
            Some((v, t)) => emit(2, s.as_bytes(), t.as_bytes(), &v.map(u64::from)),
            None => emit(2, s.as_bytes(), &[], &[]),
        }
    }
    platform_views();
    session(&[], &[], 0);
    session(
        &[
            (0, 0),
            (1, 2),
            (2, 3),
            (3, 4),
            (1, 4),
            (43, 256),
            (44, 1),
            (255, 0),
        ],
        &[],
        1,
    );
    session(&[(0, 1), (1, 2), (2, 257)], &[], 0);
    session(&[(0, 1), (1, 2)], &[], 1);
    session(&[(0, 1), (1, 2)], &[], 9);
    session(
        &[(0, 1), (1, 2), (0, 258)],
        &[(0, 3), (0, 0), (43, 1), (44, 1), (43, 259), (1, 2)],
        0,
    );
    session(&[(1, 2), (1, 3), (1, 4)], &[(1, 0), (0, 1)], 1);
    session(&[], &[(255, 257), (0, 257), (43, 43), (0, 258)], 0);
    let mut n = 0;
    while r::platform(n).is_some() {
        assert!(n < 1024);
        n += 1
    }
    for i in n..1024 {
        let s = format!("-exact-platform-color(web p{i},red)");
        let Some(V::Platform(slot)) = r::parse_platform(&s) else {
            panic!()
        };
        assert_eq!(slot, i);
        if i >= 1022 {
            emit(6, &[], &[], &[i.into(), i.into(), slot.into()])
        }
    }
    for s in [
        "-exact-platform-color(web p1023,red)",
        "-exact-platform-color(rgb(2,4,6))",
        "-exact-platform-color(white)",
    ] {
        let slot = match r::parse_platform(s).unwrap() {
            V::Platform(i) => u32::from(i),
            V::Fixed(Color(0xffffffff)) => u32::MAX,
            _ => panic!(),
        };
        emit(6, &[], &[], &[1024, slot.min(1024).into(), slot.into()])
    }
    reports();
    sessions();
    registrations();
    paint();
    // A report on the scoped role must reach the accent resolver.
    let canvas=V::Role(r::role("Canvas").unwrap());
    let accent=V::Role(r::accent());
    let owner=r::Roles::new(vec![]);
    let _bound=r::bind(&owner);
    r::set_reported([(canvas,false,Color(1234)),(canvas,true,Color(4321))]);
    let _scope=r::authored_accent(Some(canvas));
    assert_eq!(r::painted_accent(accent,false),Some(Color(1234)));
    assert_eq!(r::painted_accent(accent,true),Some(Color(4321)));
    let _live=r::live_properties(true);
    let label=r::role("-exact-label").unwrap();
    owner.set(&[(label,V::Platform(0))]);
    let resource=r::platform(0).unwrap();
    assert_eq!(spelling(V::Role(label),true),resource.text.as_ref());
    assert_eq!(V::Role(label).fallback(),resource.fallback);
    let wide=V::parse_light_dark("color(display-p3 1 0 0)").unwrap();
    assert!(matches!(wide,V::Wide(_)));
    assert_eq!(wide.fallback(),V::Fixed(Color(0xff0000ff)));
    assert_eq!(spelling(wide,true),"color(display-p3 1 0 0)");
    let before=spelling(V::Role(label),false);
    assert!(before.starts_with("var(--exact-"));
    { let _inner=r::live_properties(false); assert_ne!(before,spelling(V::Role(label),false)); }
    assert_eq!(before,spelling(V::Role(label),false));
    for name in [
        "", "aBC", "a0X", "ABC", "Éxact", "A", "Z", "[", "@", "LinkText",
    ] {
        let mut row = COLOR_ROLES[0];
        row.name = name;
        emit(
            8,
            name.as_bytes(),
            r::theme_property(&row).as_bytes(),
            &[r::is_css_system(&row) as u64, r::web_accent(&row) as u64],
        );
    }
}
fn reports() {
    fn encoded(c: V, dark: bool, color: Color) -> u64 {
        let key = match c {
            V::Role(id) => u64::from(id),
            V::Platform(id) => 256 + u64::from(id),
            _ => return u64::MAX,
        };
        (key << 33) | (u64::from(dark) << 32) | u64::from(color.0)
    }
    fn snapshot() -> Vec<u8> {
        let mut out = vec![];
        for c in (0..=255).map(V::Role).chain((0..1024).map(V::Platform)) {
            for d in [false, true] {
                if let Some(color) = r::reported(c, d) {
                    out.extend_from_slice(&encoded(c, d, color).to_le_bytes())
                }
            }
        }
        out
    }
    let tint = V::Role(r::accent());
    let highlight = V::Role(r::role("Highlight").unwrap());
    let canvas = V::Role(0);
    let regular = V::Role(43);
    for changes in [
        vec![],
        vec![(V::Platform(1023), true, 7)],
        vec![],
        vec![
            (canvas, false, 0),
            (canvas, true, 2),
            (tint, false, 3),
            (tint, true, 4),
            (highlight, true, 5),
            (V::Platform(0), false, 6),
            (V::Platform(1023), true, 7),
        ],
        vec![
            (canvas, false, 1),
            (canvas, false, 0),
            (canvas, true, 2),
            (V::Platform(0), false, 6),
            (V::Platform(1023), true, 7),
        ],
        vec![
            (tint, false, 3),
            (regular, true, 11),
            (V::Platform(1024), false, 1),
            (V::Fixed(Color(0)), true, 3),
            (V::Role(44), false, 3),
            (V::Role(255), true, 4),
        ],
        vec![
            (tint, true, 1),
            (tint, true, 2),
            (tint, true, 3),
            (tint, true, 4),
        ],
        vec![],
        vec![(canvas, false, 0), (canvas, true, 0)],
        vec![(canvas, false, 0)],
        vec![],
    ] {
        let old = r::reported_generation();
        let mut input = snapshot();
        let m = input.len() / 8;
        let entries = changes
            .into_iter()
            .map(|(c, d, v)| (c, d, Color(v)))
            .collect::<Vec<_>>();
        for &(c, d, v) in &entries {
            input.extend_from_slice(&encoded(c, d, v).to_le_bytes())
        }
        let gen = r::set_reported(entries);
        emit(7, &input, &snapshot(), &[m as u64, gen - old]);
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

fn rows(table: &[(u8, V)]) -> Vec<u8> {
    table
        .iter()
        .flat_map(|&(id, c)| {
            let (tag, v) = raw(Some(c));
            (id as u32)
                .to_le_bytes()
                .into_iter()
                .chain(tag.to_le_bytes())
                .chain(v.to_le_bytes())
        })
        .collect()
}

fn sessions() {
    let mut old = vec![];
    let pair = V::LightDark(Color(0x11112222), Color(u32::MAX));
    for next in [
        vec![],
        vec![(0, pair)],
        vec![(0, pair)],
        vec![(0, V::Fixed(Color(0x11112222)))],
        vec![(1, pair)],
        vec![(1, V::LightDark(Color(0x11112222), Color(0)))],
        vec![(1, V::Role(0)), (1, pair)],
        vec![(1, V::Role(1)), (255, pair)],
        vec![],
    ] {
        let changed = r::set_overrides(next.clone());
        let after = r::overrides();
        emit(
            9,
            &rows(&old),
            &rows(&next),
            &[changed as u64, after.len() as u64],
        );
        old = after;
    }
    let session = r::Roles::new(vec![]);
    let _scope = r::bind(&session);
    let mut seed = 6761u32;
    for i in 0..24 {
        let mut batch = session.overrides();
        let start = batch.len();
        for _ in 0..4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let id = ((seed >> 24) % 9) as u8;
            let c = match seed % 8 {
                0 => V::Role(id),
                1 => V::Role((id + 1) % 9),
                2 => pair,
                3 => V::Platform(0),
                4 => V::Wide(65535),
                5 => V::Moving([-5, 127, -32768], 255),
                6 => V::Profiled(0),
                _ => V::Fixed(Color(seed)),
            };
            batch.push((id, c));
        }
        session.set(&batch[start..]);
        let (tag, value) = raw(r::overridden(i % 9));
        emit(
            10,
            &rows(&batch),
            &rows(&session.overrides()),
            &[
                start as u64,
                (i % 9) as u64,
                tag as u64,
                value,
                session.generation(),
            ],
        );
    }
}

fn registrations() {
    std::thread::spawn(|| {
        let owners: Vec<_> = (1..=4).map(|_| r::Roles::new(vec![])).collect();
        let mut guards: Vec<_> = owners.iter().cloned().map(r::Installed::new).collect();
        let mut bound = vec![];
        let mut answers = vec![];
        let ops = [1, 2, 9, 10, 3, 1, 16, 6, 7, 16, 4, 8, 5, 17, 2, 6];
        for op in ops {
            match op {
                1..=4 => guards[op as usize - 1].install(),
                5..=8 => guards[op as usize - 5].uninstall(),
                9..=12 => bound.push(r::bind(guards[op as usize - 9].roles())),
                16 => drop(bound.pop().unwrap()),
                17 => r::install(&r::Roles::new(vec![])),
                _ => unreachable!(),
            }
            let locate = |x: &std::rc::Rc<r::Roles>| {
                owners
                    .iter()
                    .position(|v| std::rc::Rc::ptr_eq(v, x))
                    .map_or(0, |i| i as u8 + 1)
            };
            answers.push(r::installed().as_ref().map_or(0, locate));
            answers.push(locate(&r::bound()));
        }
        emit(11, &ops, &answers, &[]);
        // Neither binding should coincide with the newest installation.
        r::install(&owners[2]);
        let outer = r::bind(&owners[0]);
        let inner = r::bind(&owners[1]);
        assert!(std::rc::Rc::ptr_eq(&r::bound(), &owners[1]));
        drop(inner);
        assert!(std::rc::Rc::ptr_eq(&r::bound(), &owners[0]));
        drop(outer);
        assert!(std::rc::Rc::ptr_eq(&r::bound(), &r::installed().unwrap()));
    })
    .join()
    .unwrap()
}

fn spelling(c: V, wire: bool) -> String {
    use exact_kernel_style::gradient::ColorText;
    let mut out = String::new();
    r::reference_css(
        &mut out,
        c,
        if wire {
            ColorText::Wire
        } else {
            ColorText::Css
        },
    );
    out
}
fn project(id: u8, neutral: bool, live: bool, wire: bool) {
    let c = V::Role(id);
    let (tag, bits) = raw(Some(c.themed()));
    let (pt, pb) = raw(r::painted_override(c));
    let (ft, fb) = raw(Some(c.fallback()));
    let sys = match c.system_name() {
        Some("-exact-fill") => 2,
        None => 0,
        Some(a) => {
            assert_eq!(a, r::role_of(id).unwrap().alias);
            1
        }
    };
    let flags = neutral as u64
        + 2 * live as u64
        + 4 * wire as u64
        + 8 * r::tint(id) as u64
        + 16 * sys
        + 64 * r::is_known_reference(c) as u64;
    emit(
        12,
        &rows(&r::overrides()),
        spelling(c, wire).as_bytes(),
        &[
            id as u64,
            flags,
            tag as u64,
            bits,
            pt as u64,
            pb,
            ft as u64,
            fb,
            r::accent() as u64,
        ],
    );
}

fn paint() {
    use exact_kernel_style::{StyleId, StyleProps, StyleValue};
    let id = |s| r::role(s).unwrap();
    let a = id("AccentColor");
    let l = id("LinkText");
    let canvas = id("Canvas");
    let ink = id("CanvasText");
    let label = id("-exact-label");
    let pair = |x, y| V::LightDark(Color(x), Color(y));
    let theme = pair(0x2f6b3fff, 0x7cc08aff);
    let fixed = V::Fixed(Color(0x11223344));
    for neutral in [false, true] {
        r::set_column(if neutral {
            r::Column::Neutral
        } else {
            r::Column::Apple
        });
        for id in (0..=COLOR_ROLES.len() as u8).chain([255]) {
            for wire in [false, true] {
                project(id, neutral, false, wire)
            }
        }
    }
    r::set_column(r::Column::Apple);
    let mut masked = StyleProps::default();
    masked
        .set_dynamic(StyleId::TextColor, &StyleValue::Text("red".into()))
        .unwrap();
    for table in [
        vec![],
        vec![(ink, pair(0x1f2a22ff, 0xece7daff))],
        vec![(a, theme), (id("Highlight"), theme)],
        vec![(id("-exact-system-red"), pair(0xff7878ff, 0xff7878ff))],
        vec![
            (ink, fixed),
            (canvas, theme),
            (id("HighlightText"), fixed),
            (a, theme),
            (label, fixed),
        ],
        vec![(canvas, V::Role(l)), (a, fixed)],
        vec![
            (canvas, V::Role(ink)),
            (ink, V::Role(label)),
            (label, V::Role(l)),
        ],
        vec![(canvas, V::Role(ink)), (ink, V::Role(canvas))],
        vec![(a, V::Role(l)), (canvas, V::Role(id("-exact-link")))],
        vec![(l, fixed), (a, V::Role(l))],
    ] {
        let owner = r::Roles::new(table);
        let _scope = r::bind(&owner);
        let input = rows(&owner.overrides());
        let active = r::overridden_canvas_text();
        let plain = r::scheme_color(&StyleProps::default());
        let said = r::scheme_color(&masked);
        assert!(plain.is_empty());
        assert_eq!(
            said,
            if active {
                "--exact-scheme-color:initial;"
            } else {
                ""
            }
        );
        if owner
            .overrides()
            .iter()
            .all(|(_, c)| !matches!(c, V::Role(_)))
        {
            emit(
                13,
                &input,
                r::theme_css().as_bytes(),
                &[active as u64, (!said.is_empty()) as u64],
            );
        }
        for classes in [
            vec![],
            vec!["foo"],
            vec!["color-scheme:dark"],
            vec![
                "color-scheme:light",
                "color-scheme:dar",
                "color-scheme:ligh",
                "xcolor-scheme:dark;",
                "",
                " ",
                "COLOR-SCHEME:dark",
                "light",
                "x",
                "color-scheme:light;",
            ],
        ] {
            let text = classes.join("\0");
            let result = r::scheme_classes(
                &classes
                    .iter()
                    .copied()
                    .map(String::from)
                    .collect::<Vec<_>>(),
            );
            emit(
                14,
                text.as_bytes(),
                result.as_bytes(),
                &[active as u64, classes.len() as u64],
            )
        }
        for live in [true, false] {
            let _guard = r::live_properties(live);
            for id in [a, l, canvas, ink, label, id("-exact-link")] {
                for wire in [false, true] {
                    project(id, false, live, wire)
                }
            }
        }
    }
    for prior in [None, Some(fixed)] {
        let _outer = r::authored_accent(prior);
        for next in [
            None,
            Some(V::Role(a)),
            Some(theme),
            Some(fixed),
            Some(V::Role(l)),
        ] {
            for c in [V::Role(a), V::Role(l), V::Role(ink), fixed, V::Role(255)] {
                let accented = r::accented(c, next);
                assert_eq!(r::scoped_accent(), prior);
                let scope = r::authored_accent(next);
                let current = r::scoped_accent();
                let light = r::painted_accent(c, false);
                let dark = r::painted_accent(c, true);
                let mut bytes = vec![];
                for x in [prior, next, Some(c), Some(accented), current] {
                    let (tag, v) = raw(x);
                    bytes.extend(tag.to_le_bytes());
                    bytes.extend(v.to_le_bytes());
                }
                drop(scope);
                assert_eq!(r::scoped_accent(), prior);
                let _clear = r::authored_accent(None);
                let rgb = |c: Option<Color>| c.map_or(u64::MAX, |v| v.0.into());
                emit(
                    15,
                    &bytes,
                    &[],
                    &[
                        rgb(light),
                        rgb(dark),
                        rgb(current.map(|v| v.resolve(false))),
                        rgb(current.map(|v| v.resolve(true))),
                    ],
                );
            }
        }
    }
    for c in [
        fixed,
        theme,
        V::Platform(0),
        V::Platform(u16::MAX),
        V::Profiled(1),
        V::Moving([-32768, 0, 2048], 128),
        V::Moving([32767, -1, 1024], 255),
    ] {
        let (tag, bits) = raw(Some(c));
        let (ft, fb) = raw(Some(c.fallback()));
        let (rt, rb) = raw(match c {
            V::Platform(i) => r::platform(i).map(|p| p.fallback),
            _ => None,
        });
        assert_eq!(r::painted_override(c), None);
        assert_eq!(c.themed(), c);
        assert_eq!(c.system_name(), None);
        emit(
            16,
            &[],
            &[],
            &[
                tag as u64,
                bits,
                ft as u64,
                fb,
                rt as u64,
                rb,
                r::is_known_reference(c) as u64,
            ],
        );
    }
}
fn platform_views() {
    for text in [
        "-exact-platform-color(ios rolesTestReportColor, light-dark(#010203, #040506))",
        "-exact-platform-color(ios systemMintColor, macos systemMintColor, light-dark(#00c7be, #63e6e2))",
        "-exact-platform-color(macos systemMintColor,ios systemMintColor,light-dark(#00c7be,#63e6e2))",
        "-exact-platform-color(ios systemOrangeColor, web orange, #010203)",
        "-exact-platform-color(ios systemTealColor, light-dark(#30b0c7, #40c8e0))",
        "-exact-platform-color(ios systemMintColor)", "-exact-platform-color(ios _privateColor, #000)",
        "-exact-platform-color(ios new, #000)", "-exact-platform-color(ios labelColor, label)",
        "-exact-platform-color(android x, #000)", "-exact-platform-color(ios named:Brand, #c8102e)",
    ]{
        let Some((words,names))=platform(text) else {emit(2,text.as_bytes(),&[],&[]);continue};
        emit(2,text.as_bytes(),names.as_bytes(),&words.map(u64::from));
        let c=r::parse_platform(text).unwrap();
        let V::Platform(i)=c else {unreachable!()};
        let p=r::platform(i).unwrap();
        let web=p.web.as_deref().unwrap_or("");
        let (tag,bits)=raw(Some(p.fallback));
        let data=format!("{web}{}",p.text);
        for wire in [false,true] {
            emit(17,data.as_bytes(),spelling(c,wire).as_bytes(),&[i.into(),web.len() as u64,tag.into(),bits,wire as u64])
        }
    }
    for mac in [false, true] {
        for (c, name) in r::references(mac) {
            let (cursor, s) = match c {
                V::Role(i) => (i as u64, vec![]),
                V::Platform(i) => {
                    let p = r::platform(i).unwrap();
                    let ios = p.ios.as_deref().unwrap_or("");
                    let mac = p.macos.as_deref().unwrap_or("");
                    (256 + i as u64, format!("{ios}\0{mac}").into_bytes())
                }
                _ => unreachable!(),
            };
            emit(18, &s, name.as_bytes(), &[cursor, mac as u64]);
        }
    }
}
