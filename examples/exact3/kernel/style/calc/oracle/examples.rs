use exact_kernel_style::style::{
    calc::{self, ks_observe as q, ContainerUnit, Node, Unit},
    intern::Table,
    Dimension, Env,
};
use std::sync::{Arc, LazyLock, Mutex};
fn emit(mode: u32, s: &[u8], t: &[u8], words: &[u64]) {
    let mut payload = [0u64; 8];
    payload[..words.len()].copy_from_slice(words);
    print!("calc ");
    for b in [
        mode,
        u32::try_from(s.len()).unwrap(),
        u32::try_from(t.len()).unwrap(),
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .chain(payload.into_iter().flat_map(u64::to_le_bytes))
    .chain(s.iter().chain(t).copied())
    {
        print!("{b:02x}")
    }
    println!()
}
fn text(s: &str) {
    let (n, p) = q::number(s).unwrap_or_default();
    let unit = ContainerUnit::parse(s).map_or(0, |u| u as u64 + 13);
    let (math, trigger, matched) = q::owner(s);
    let (found, want) = q::substitution(s);
    emit(
        0,
        s.as_bytes(),
        &[],
        &[
            n.to_bits(),
            p as u64,
            unit,
            math as u64,
            trigger as u64,
            matched as u64,
            found.map_or(2, u64::from),
            want.map_or(2, u64::from),
        ],
    );
}
fn wire(s: &[u8], basis: Option<f64>) {
    let (pos, tree) = q::scan(s);
    let mut env = Env::new(0., 0., 0., 0.);
    env.viewport_width = 320.;
    env.viewport_height = 160.;
    env.screen = Some((960., 540.));
    env.root_font_size = 18.;
    let mut bytes = vec![];
    let mut ok = false;
    let mut answer = None;
    if let Some(ref n) = tree {
        bytes = q::wire(n);
        ok = q::authored(n);
        answer = n.value(&env, basis)
    }
    emit(
        2,
        s,
        &bytes,
        &[
            pos as u64,
            tree.is_some() as u64,
            ok as u64,
            basis.is_some() as u64,
            basis.unwrap_or_default().to_bits(),
            answer.is_some() as u64,
            answer.map_or(0, |v| {
                if v.is_nan() {
                    f64::NAN.to_bits()
                } else {
                    v.to_bits()
                }
            }),
        ],
    );
}
fn val(x: f64, u: u8) -> Vec<u8> {
    let mut b = vec![0];
    b.extend(x.to_le_bytes());
    b.push(u);
    b
}
fn main() {
    expressions();
    for s in [
        "",
        "+",
        "-",
        ".",
        "-0",
        "-0.0px",
        "+2.",
        "-.5",
        "-.5e+",
        ".e0",
        "2E-2rem",
        "0E3",
        "1e-999",
        "-2e999",
        "4.9406564584124654e-324",
        "12px",
        "2e+2",
        "1e",
        "4E",
        "23em",
        "1.5e2%",
        "cqw",
        "CqW",
        "cqh",
        "cqi",
        "CQB",
        "cqMin",
        "cqMAX",
        "cqmaxx",
        "calc(1px)",
        "env(safe-area-inset-top,1px)",
        "env(viewport-segment-left 0 1,10px)",
        "calc(var(--exact-keyboard-inset-bottom) + 1px)",
        "var(--exact-safe-area-inset-left, 1px)",
        "var(--exact-safe-area-inset-left)",
        "var(--exact-layout-margins-inset-top)",
        "var(--exact-readable-content-corners-inset-left)",
        "var(--exact-layout-margins-corners-inset-top)",
        "--exact-keyboard-inset-bottom",
        "var(--EXACT-keyboard-inset-bottom)",
        "min(1px,2px)",
        "!",
    ] {
        text(s)
    }
    for d in [31, 32, 33, 66, 67] {
        text(&format!(
            "{}var(--exact-keyboard-inset-bottom){}",
            "calc(".repeat(d),
            ")".repeat(d)
        ))
    }
    for v in [
        0.0,
        -0.,
        1.25,
        -2.5,
        1e-20,
        1e23,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
        33554432.,
        -33554432.,
        33554436.,
        -33554436.,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        for (u, s) in [
            (Unit::Number, ""),
            (Unit::Px, "px"),
            (Unit::Percent, "%"),
            (Unit::Rem, "rem"),
        ] {
            emit(
                1,
                s.as_bytes(),
                q::literal(v, u).as_bytes(),
                &[v.to_bits(), calc::narrow(v).to_bits() as u64],
            );
        }
    }
    wire(&[], None);
    for tag in 0..=255 {
        wire(&[tag], None);
        wire(&[1, tag, 0, 0], None);
        wire(&val(-12.5, tag), Some(-400.));
    }
    for i in 0..=10 {
        wire(&val(1., 2)[..i], None)
    }
    for s in [
        &[1, 8, 0][..],
        &[1, 13, 255, 255],
        &[8, 2],
        &[8, 1],
        &[8, 0, 0],
        &[8, 0, 0, 0],
        &[2, 0],
        &[3, 0],
        &[6, 0],
        &[7, 0],
        &[2, 2, 1, 0, 1, 1, 255],
    ] {
        wire(s, None)
    }
    for tag in [2, 3, 6, 7] {
        let mut b = vec![tag, 3];
        for (v, u) in [(3., 2), (22., 1), (-3., 2)] {
            b.extend(val(v, u))
        }
        wire(&b, Some(33.));
        wire(&b, None)
    }
    for mask in 0..8 {
        let mut b = vec![8];
        for (j, x) in [11., 4., 3.].into_iter().enumerate() {
            b.push((mask >> j) & 1);
            if mask & (1 << j) != 0 {
                b.extend(val(x, 2))
            }
        }
        wire(&b, None)
    }
    for d in [1, 31, 32, 33, 65, 66, 67] {
        for tag in [4, 5, 6, 7] {
            let mut b = if tag > 5 {
                vec![tag, 1].repeat(d)
            } else {
                vec![tag; d]
            };
            b.extend(val(-0., 2));
            wire(&b, None)
        }
    }
    for n in [31, 32, 33, 255] {
        let mut b = vec![6, n];
        for i in 0..n {
            b.extend(val(i as f64, 1))
        }
        wire(&b, Some(-1.))
    }
    for tag in [2, 6, 7] {
        for (x, y) in [
            (2., 1.),
            (-0., 0.),
            (0., -0.),
            (f64::NAN, 1.),
            (2., f64::NAN),
        ] {
            for u in [1, 2, 3, 18] {
                let mut b = vec![tag, 3];
                b.extend(val(x, u));
                b.extend(val(4., 128));
                b.extend(val(y, u));
                wire(&b, Some(200.));
                let n = q::scan(&b).1.unwrap();
                emit(3, &b, &q::wire(&q::folded(n)), &[]);
            }
        }
    }
    for tag in [2, 6, 7] {
        let mut b = vec![tag, 20];
        for u in (0..=18).rev().chain([128]) {
            b.extend(val(u as f64, u))
        }
        let n = q::scan(&b).1.unwrap();
        emit(3, &b, &q::wire(&q::folded(n)), &[]);
    }
    for s in ["", "x", "env(safe-area-inset-top, 1px)", "😀\0\r\n"] {
        emit(4, s.as_bytes(), &q::fallback(s), &[])
    }
    for b in [None, Some(123.25), Some(-0.)] {
        for (i, n) in [
            Dimension::Points(-0.),
            Dimension::Percent(75.),
            Dimension::Calc(75., -3.),
        ]
        .into_iter()
        .enumerate()
        {
            let v = q::sub(n, &Env::new(0., 0., 0., 0.), b);
            emit(
                5,
                &[],
                &[],
                &[
                    i as u64,
                    b.is_some() as u64,
                    b.unwrap_or_default().to_bits(),
                    v.is_some() as u64,
                    v.unwrap_or_default().to_bits(),
                ],
            )
        }
    }
    static TABLE: LazyLock<Mutex<Table<Arc<[u8]>, ()>>> =
        LazyLock::new(|| Mutex::new(Table::new()));
    let key: Arc<[u8]> = Arc::from(&b"abc"[..]);
    let a = Table::intern(&TABLE, key.clone(), ());
    let id = a.id;
    let same = Table::intern(&TABLE, key.clone(), ());
    assert!(Arc::ptr_eq(&a, &same));
    assert!(Arc::ptr_eq(&a, &TABLE.lock().unwrap().get(id).unwrap()));
    drop(same);
    drop(a);
    assert!(TABLE.lock().unwrap().get(id).is_none());
    let count = Arc::strong_count(&key);
    let b = Table::intern(&TABLE, key.clone(), ());
    emit(6, &[], &[], &[id as u64, b.id as u64, count as u64]);
    parser_cases();
    substitution_cases();
    entry_cases();
}

fn expressions() {
    let mut inputs = vec![];
    for unit in (0..=18).chain([128]) {
        for x in [-0., -1.25, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            inputs.push(val(x, unit));
        }
    }
    for t in (0..14).chain(16..40) {
        let mut b = vec![1, t];
        if (8..14).contains(&t) {
            b.extend([23, 255]);
        }
        inputs.push(b)
    }
    for mask in 0..8 {
        let mut b = vec![8];
        for i in 0..3 {
            b.push(mask >> i & 1);
            if mask >> i & 1 != 0 {
                b.extend(val([10., 4., 2.][i], 2));
            }
        }
        inputs.push(b)
    }
    for op in [2, 3, 6, 7] {
        let mut b = vec![op, 5, 2, 2];
        b.extend(val(-3., 1));
        b.extend(val(-2., 2));
        b.extend([4, 1, 1, 5, 5]);
        b.extend(val(2., 0));
        b.extend(val(f64::NEG_INFINITY, 2));
        b.extend(val(-0., 128));
        inputs.push(b);
    }
    for (tree, unit) in [
        (vec![3, 2], 2),
        (vec![3, 2, 3, 2], 1),
        (vec![4, 2, 2], 2),
        (vec![4, 4], 2),
        (vec![5, 5], 1),
        (vec![5], 0),
        (vec![4], 0),
        (vec![2, 2, 2, 2], 2),
        (vec![4, 2, 2, 4, 1, 1], 2),
        (vec![4, 2, 2, 1, 1], 2),
    ] {
        let mut b = tree.clone();
        let count = match tree.as_slice() {
            [3, 2, 3, 2] | [2, 2, 2, 2] => 2,
            [3, 2] | [4, 2, 2] => 1,
            _ => 0,
        };
        for j in 0..count {
            b.extend(val(2. + j as f64, 0));
        }
        b.extend(val(7., unit));
        inputs.push(b)
    }
    let mut times = vec![3, 2];
    times.extend(val(3., 0));
    times.extend([2, 2]);
    times.extend(val(-4., 2));
    times.extend(val(2., 1));
    inputs.push(times);
    for b in inputs {
        let n = q::scan(&b).1.unwrap();
        emit(7, &b, q::css(&n).as_bytes(), &[]);
        emit(8, &b, &q::wire(&q::folded(n)), &[]);
    }
}

fn calculation(s: &str) {
    let n = q::parsed(s);
    let mut words = [q::decision(s), 0, 0, 0, 0];
    let mut bytes = vec![];
    if let Some(n) = n {
        bytes = q::wire(&n);
        words[1] = q::flags(&n);
        words[2..].copy_from_slice(&q::compact(n));
    }
    emit(9, s.as_bytes(), &bytes, &words);
}
fn parser_cases() {
    exact_kernel_style::link_segments();
    for s in [
        "min(17px, 53%)",
        "min(0px, 54%)",
        "min(199999px, 54%)",
        "calc(1px - 2% + 3px)",
        "clamp(none, 20%, none)",
        "clamp(2px, min(5px, 10%), 90%)",
        "calc(2 * (3rem + 4px))",
        "max(1vw, 2cqi)",
        "calc(1px+ 2px)",
        "calc(1px +2px)",
        "calc(1px/**/+ 2px)",
        "calc(1px / 1px)",
        "calc(1px * 1px)",
        "calc(2px/0)",
        "calc(2 + 1px)",
        "calc(1px / pi)",
        "calc(e * 1px)",
        "calc(-infinity * 1%)",
        "calc(NaN * 1px)",
        "calc(infinity * 1rem)",
        "calc(0)",
        "calc(1px",
        "calc(1px))",
        "min()",
        "clamp()",
        "max(none, 1px)",
        "clamp(1px,none,2px)",
        "clamp(none,2px)",
        "calc(2em)",
        "calc(2fr)",
        "calc(unknown())",
        "auto",
        "10px",
        "0",
        "1cqw",
        "1PX + min(1%, 2px)",
        "0.1%",
        "1.5vw",
        "calc(20% + 1px)",
        "calc(0.1% + 1px)",
        "calc(1e999px)",
        "calc(1px + (2px - (10% + 1px)))",
        "env(safe-area-inset-top)",
        "env(titlebar-area-x)",
        "env(viewport-segment-right 2 +3)",
        "env(viewport-segment-width 0)",
        "env(viewport-segment-width -1 0)",
        "env(viewport-segment-width 16 0)",
        "env(bad)",
        "min(env(bad),1px)",
        "env(safe-area-inset-left, 0px)",
        "var(--exact-safe-area-inset-top)",
        "var(--bad)",
        "var(--exact-safe-area-inset-top,1px)",
        "var(--exact-keyboard-inset-bottom)",
        "calc(env(-exact-safe-area-corners-inset-bottom) + 7px)",
        "calc(0px + env(safe-area-inset-left))",
        "calc(1px + env(safe-area-inset-left))",
        "c\\61 lc(1p\\78 )",
        "/*a*/MiN(1px,2rem)",
        "calc(1px * (pi + 2))",
    ] {
        calculation(s)
    }
    for u in [
        "px", "rem", "vw", "vh", "vmin", "vmax", "svw", "svh", "lvw", "lvh", "dvw", "dvh", "cqw",
        "cqh", "cqi", "cqb", "cqmin", "cqmax", "in", "cm", "mm", "q", "pt", "pc", "ch", "lh",
    ] {
        calculation(&format!("calc(2.5{u})"))
    }
    for depth in [31, 32, 33, 66, 67] {
        calculation(&format!(
            "{}1%{}",
            "clamp(none, ".repeat(depth),
            ", none)".repeat(depth)
        ));
        calculation(&format!(
            "min({})",
            (0..depth)
                .map(|i| format!("{i}%"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
}

fn substitution_cases() {
    emit(12, &[], &q::signs(), &[]);
    for (i, key) in ["top", "right", "bottom", "left"].iter().enumerate() {
        let text = format!("var(--exact-safe-area-inset-{key})");
        let n = q::parsed(&text).unwrap();
        emit(
            13,
            text.as_bytes(),
            &[],
            &[i as u64, q::local_points(&n).unwrap() as u64],
        );
    }
    for text in [
        "calc(env(safe-area-inset-top, 1px) + env(viewport-segment-width 1 0, 1)0px)",
        "calc(1px +env(viewport-segment-width 1 0, 2px) )",
        "calc(1px /env(viewport-segment-width 1 0, *2))",
        "env(viewport-segment-width 1 0, a)x",
        "env(viewport-segment-width 1 0, /* c */ auto /* d */)",
        "env(viewport-segment-width 1 0) env(viewport-segment-width 1 0, 1px)",
        "env(viewport-segment-width 1 0, env(titlebar-area-x, 7px))",
        "env(titlebar-area-x,env(safe-area-inset-left,20px))",
        "env(titlebar-area-x,env(unknown))",
        "env(titlebar-area-x, 3rem)",
        "env(titlebar-area-x, 1px;)",
        "env(titlebar-area-x, 1px) !",
        "env(viewport-segment-width +1 0,)",
        "env(safe-area-inset-right,)",
        "env(titlebar-area-x, [a b] {c})",
        "env(titlebar-area-x, url(1rem))",
        "env(titlebar-area-x, url(bad name))",
        "env(titlebar-area-x, URL(a\\)b))",
        "env(titlebar-area-x, url(  \"a b\" ))",
        "env(titlebar-area-x, url(a/**/b))",
        "env(titlebar-area-x, url(a(b)))",
        "env(titlebar-area-x, <!--a-->)",
        "env(titlebar-area-x, -->x)",
        "env(titlebar-area-x, url(bad\\\nname))",
        "env(titlebar-area-x, url( valid  ))",
        "env(titlebar-area-x, u\\72l(2em))",
        "env(safe-area-inset-left, 1rem)",
        "env(viewport-segment-left 0 1, var(--exact-keyboard-inset-bottom))",
        "var(--exact-safe-area-inset-left, 1px)",
        "var(--exact-safe-area-inset-top, 0)",
        "var(--exact-safe-area-inset-bottom, -2px)",
        "var(--exact-safe-area-inset-left, 5%)",
        "var(--exact-layout-margins-corners-inset-left, 5px)",
        "var(--exact-safe-area-corners-inset-top)",
        "var(--exact-keyboard-inset-bottom)",
        "calc(var(--exact-keyboard-inset-bottom) + 10%)",
        "var(--exact-layout-margins-inset-top)",
        "calc(2px + var(--exact-readable-content-inset-left))",
        "var(--exact-readable-content-corners-inset-bottom)",
        "var(--unknown)",
        "auto",
        "a/**/b",
    ] {
        let v = q::substituted(text);
        let (found, owner) = q::substitution(text);
        emit(
            10,
            text.as_bytes(),
            v.as_deref().unwrap_or("").as_bytes(),
            &[
                v.is_some() as u64,
                found.map_or(2, u64::from),
                owner.map_or(2, u64::from),
                q::local_reads(text),
                q::auto(text) as u64,
            ],
        );
        for bind in [true, false] {
            let css = q::owner_css(text, bind);
            emit(
                11,
                text.as_bytes(),
                css.as_deref().unwrap_or("").as_bytes(),
                &[bind as u64],
            )
        }
    }
}
fn entry_cases() {
    let live = "var(--exact-keyboard-inset-bottom)";
    assert_eq!(q::live_owner(live).as_deref(), Some(live));
    assert_eq!(q::live_owner("12px"), None);
    assert_eq!(
        q::sub_comparison("min(50%, 4px)", Some(6.)),
        Some(3f64.to_bits())
    );
    assert_eq!(q::sub_comparison("min(50%, 4px)", None), None);
    assert_eq!(
        q::sub_comparison("calc(var(--exact-safe-area-inset-top) + 10%)", Some(10.)),
        Some(5f64.to_bits())
    );
    assert_eq!(q::sub_comparison("env(titlebar-area-x)", None), None);
    assert!(!q::missing("env(safe-area-inset-top)"));
    assert!(q::missing("env(viewport-segment-right 2 0)"));
    assert!(q::missing("env(titlebar-area-x)"));
    for s in [
        "env(safe-area-inset-left)",
        "env(titlebar-area-y)",
        "env(-exact-safe-area-corners-inset-left)",
        "var(--exact-safe-area-inset-bottom)",
        "env(viewport-segment-right 1 0)",
        "env(viewport-segment-bottom 0 0)",
        "env(viewport-segment-left 2 0)",
    ] {
        let v = q::project(s);
        emit(
            16,
            &q::wire(&q::parsed(s).unwrap()),
            &[],
            &[v.is_some() as u64, v.unwrap_or_default()],
        );
    }
    for s in ["auto", "12px", "invalid", "1em"] {
        emit(17, s.as_bytes(), &[], &[q::resolve(s)]);
    }
    calculation("env(viewport-segment-right 0.1 1)");
    calculation("calc(none)");
    for s in [
        "min(17px, 53%)",
        "calc(5px)",
        "calc(1.5% + 3px)",
        "calc(1rem + 2%)",
        "min(10%, 20%)",
        "calc(1px + 1cqb)",
        "env(titlebar-area-x)",
        "calc(1px / 0)",
        "calc(NaN * 1rem)",
    ] {
        let n = q::parsed(s).unwrap();
        let data = q::wire(&n);
        emit(14, &data, &[], &q::entry(&data));
        if s == "min(17px, 53%)" {
            emit(15, &data, &[], &[q::snapshot(&n).unwrap().to_bits()]);
        }
    }
    for text in [
        "env(titlebar-area-x, 1px)",
        "env(safe-area-inset-top, 10px)",
        "min(10%, 20%)",
        "auto",
        "",
    ] {
        let data = q::fallback(text);
        let key = if text.starts_with("env") {
            let mut k = data.clone();
            k.extend([0, 0]);
            k
        } else {
            vec![]
        };
        emit(14, &data, &key, &q::entry(&data));
    }
    for data in [
        vec![],
        vec![9],
        vec![9, 1, 0, 0],
        vec![9, 2, 0, 0, 0, 1],
        vec![9, 1, 0, 0, 1],
        vec![9, 1, 0, 0, 0, 255],
        vec![0],
        vec![6, 0],
        vec![2, 0],
        vec![4, 1, 2],
        vec![8, 0, 0, 0],
        vec![1, 14],
        vec![1, 8, 2],
        vec![255],
    ] {
        emit(14, &data, &[], &q::entry(&data));
    }
}
