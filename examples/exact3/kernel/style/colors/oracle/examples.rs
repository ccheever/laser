include!("colors_reference.inc");
use exact_kernel_style::{style::probe_linear, StyleId};
fn emit(mode: u32, ok: bool, v: Words, s: &str, t: &str) {
    print!("colors ");
    for b in [mode, ok as u32, u32::try_from(s.len()).unwrap(), u32::try_from(t.len()).unwrap()]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .chain(v.into_iter().flat_map(u64::to_le_bytes))
        .chain(s.bytes())
        .chain(t.bytes())
    {
        print!("{b:02x}")
    }
    println!()
}
fn pressure() {
    let holder = w::Holder::new();
    for i in 0..3072 {
        let c = w::parse_wide(&format!("color(srgb {i}.5 0 0)")).unwrap();
        assert_eq!(c, ColorValue::Wide(i));
    }
    let mut left = w::WideMark::default();
    let mut right = w::WideMark::default();
    for i in [0, 63, 64, 1023, 2047, 3071, 4095, 65535] {
        left.slot(i)
    }
    right.color(ColorValue::Wide(4097));
    right.color(ColorValue::Fixed(Color::BLACK));
    left.union(&right);
    let mut v = [0; 14];
    let slots = left.slots();
    v[0] = slots.len() as u64;
    for (i, slot) in slots.into_iter().enumerate() {
        v[1 + i] = slot as u64
    }
    assert_eq!(format!("{left:?}"), format!("WideMark({} slots)", v[0]));
    let retained = w::wide(2046).unwrap();
    assert!(std::sync::Arc::ptr_eq(&retained, &w::wide(2046).unwrap()));
    let captured = w::Values::of([
        ColorValue::Wide(0),
        ColorValue::Wide(2046),
        ColorValue::Wide(2046),
    ]);
    use exact_kernel_style::svg::{Paint, PaintFallback};
    use w::{Colors, Settle};
    let mut paints = [
        Some(Paint::Url(
            "a".into(),
            PaintFallback::Color(ColorValue::Wide(2046)),
        )),
        None,
    ];
    let mut painted = w::WideMark::default();
    paints.colors(&mut painted);
    assert_eq!(painted.slots(), vec![2046]);
    paints.settle();
    let mut after = w::WideMark::default();
    paints.colors(&mut after);
    assert!(after.slots().is_empty());
    assert_eq!(
        paints[0],
        Some(Paint::Url(
            "a".into(),
            PaintFallback::Color(captured.get(2046).unwrap().fallback())
        ))
    );
    let batch = w::Batch::open();
    let keep = w::Keep::of(|m| m.slot(2046));
    let copy = keep.clone();
    assert_eq!(copy, w::Keep::default());
    drop((keep, copy, batch));
    holder.publish(left);
    let Some(ColorValue::Wide(id)) = w::parse_wide("color(srgb 3072.5 0 0)") else {
        panic!()
    };
    assert_eq!(
        captured.get(2046).unwrap().text.as_ref(),
        "color(srgb 2046.5 0 0)"
    );
    assert!(std::sync::Arc::ptr_eq(
        &retained,
        &captured.get(2046).unwrap()
    ));
    assert_eq!(std::sync::Arc::strong_count(&retained), 2);
    assert!(captured.get(id).is_none());
    assert!(w::wide(2046).is_none());
    assert!(w::wide(2046).is_none());
    assert!(w::Holder::needed());
    v[9] = captured.get(0).is_some() as u64;
    v[10] = id as u64;
    v[11] = w::used() as u64;
    v[12] = w::wide(2047).is_some() as u64;
    v[13] = w::refusals();
    emit(7, true, v, "", "");
    let mut all = w::WideMark::default();
    for slot in 0..4096 {
        all.slot(slot)
    }
    holder.publish(all);
    let mut counts = [0; 14];
    counts[0] = w::used() as u64;
    for i in 0..4096 - w::used() {
        w::parse_wide(&format!("color(srgb {}.5 0 0)", i + 3073)).unwrap();
    }
    counts[1] = w::used() as u64;
    counts[2] = w::parse_wide("color(srgb 9000.5 0 0)").is_none() as u64;
    counts[3] = w::parse_wide("color(srgb 9001.5 0 0)").is_none() as u64;
    counts[4] = w::refusals();
    counts[5] = (w::parse_wide("color(srgb 3072.5 0 0)") == Some(ColorValue::Wide(id))) as u64;
    holder.publish(w::WideMark::default());
    counts[6] = w::parse_wide("color(srgb 9001.5 0 0)").is_some() as u64;
    counts[7] = w::used() as u64;
    emit(10, true, counts, "", "");
}
fn main() {
    let padding = "\u{2003}".repeat(349_526);
    assert_eq!(Color::parse(&format!("{padding}red{padding}")), Color::parse("red"));
    assert!(Color::parse(&format!("{padding}re {padding}d")).is_none());
    assert!(Color::parse_hex(&format!("{padding}#fff")).is_none());
    use exact_kernel_style::style::symbols::SymbolPalette;
    use w::Colors;
    for size in [4095, 4096, 4097, 8193] {
        let mut list = vec![ColorValue::Fixed(Color::BLACK); size];
        list[0] = ColorValue::Wide(4097);
        list[size - 1] = ColorValue::Wide(4110);
        let mut mark = w::WideMark::default();
        SymbolPalette(list).colors(&mut mark);
        assert_eq!(mark.slots(), vec![1, 14]);
    }
    pressure();
    let _scope = scope();
    for s in include_str!("colors_cases.inc").lines().chain([
        "  red ",
        "  #fff ",
        " light-dark(red, lch(50 20 0))  ",
    ]) {
        for mode in 0..5 {
            if let Some((v, t)) = parse(mode, s) {
                emit(mode, true, v, s, &t)
            } else {
                emit(mode, false, [0; 14], s, "")
            }
        }
    }
    for value in [
        -2.0f64,
        -0.0,
        0.,
        0.00000001,
        0.0031308,
        0.01,
        0.125,
        0.5,
        0.999,
        1.,
        2.,
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ] {
        let mut v = [0; 14];
        let a = [value, 0.4, 0.9];
        v[..3].copy_from_slice(&a.map(f64::to_bits));
        v[3] = value.to_bits();
        v[4] = probe_linear(a, value).0 as u64;
        emit(5, true, v, "", "")
    }
    for id in StyleId::ALL {
        let mut v = [0; 14];
        v[0] = id.codec() as u64;
        emit(6, w::coloured().has(id), v, "", "")
    }
    let name = "color(--Brand 1)";
    let old = p::parse_profiled(name).unwrap();
    let css_space = " ".repeat((1 << 20) + 3);
    assert_eq!(p::parse_profiled(&format!("{css_space}{name}{css_space}")), Some(old));
    assert!(p::parse_profiled(&format!("{padding}{name}")).is_none());
    let wide = "lab(1 2 3)";
    assert_eq!(w::parse_wide(&format!("{padding}{wide}{padding}")), w::parse_wide(wide));
    {
        let _scope = p::declarations([("--Brand", "new.icc", "auto")]);
        let new = p::parse_profiled(name).unwrap();
        assert_ne!(old, new);
        let _empty = p::declarations([]);
        assert_eq!(p::parse_profiled(name), None);
    }
    assert_eq!(p::parse_profiled(name), Some(old));
    std::thread::spawn(move || {
        let _holder = w::Holder::new();
        assert_eq!(p::parse_profiled(name), None);
        assert!(w::parse_wide("lab(1 2 3)").is_some());
    })
    .join()
    .unwrap();
    for i in 0..1025 {
        let s = format!("color(--b {i}.75)");
        if p::parse_profiled(&s).is_none() {
            break;
        }
    }
    let mut v = [0; 14];
    v[0] = (0..=1024).filter(|i| p::profiled(*i).is_some()).count() as u64;
    let first = p::profiled(0).unwrap();
    let Some(ColorValue::Profiled(id)) = p::parse_profiled(&first.text) else {
        panic!()
    };
    v[1] = id as u64;
    emit(
        8,
        p::parse_profiled("color(--b 5000.75)").is_none(),
        v,
        "",
        "",
    );
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    w::set_available(|_| CALLS.fetch_add(1, Ordering::Relaxed) == 0);
    w::set_available(|_| true);
    assert!(w::parse_wide("light-dark(red,lab(5 6 7))").is_none());
    assert_eq!(CALLS.load(Ordering::Relaxed), 2);
    assert!(w::parse_wide("light-dark(red,lab(5 6 7))").is_none());
    assert_eq!(CALLS.load(Ordering::Relaxed), 3);
    for s in ["color(--Brand 1)", "color(--dci-p3 1 2 3)"] {
        emit(9, p::parse_profiled(s).is_some(), [0; 14], s, "")
    }
}
