use exact_kernel_style::{style::roles as r, Color, ColorValue as V, COLOR_ROLES};
fn unpack(v: V) -> (u32, u32, u32) {
    match v {
        V::Fixed(c) => (0, c.0, 0),
        V::LightDark(a, b) => (1, a.0, b.0),
        _ => panic!("{v:?}"),
    }
}
fn platform(s: &str) -> Option<([u32; 9], String)> {
    let V::Platform(id) = r::parse_platform(s)? else {
        panic!("unexpected saturation {s:?}")
    };
    let p = r::platform(id).unwrap();
    let mut v = [0; 9];
    // Copy name bytes from the stock result. Indices are an adapter detail.
    let mut names = String::new();
    for (i, t) in [&p.ios, &p.macos, &p.web].iter().enumerate() {
        if let Some(n) = t {
            v[i * 2 + 1] = n.len() as u32;
            names.push_str(n);
        }
    }
    let (a, b, c) = unpack(p.fallback);
    v[6..].copy_from_slice(&[a, b, c]);
    names.push_str(&p.text);
    Some((v, names))
}
