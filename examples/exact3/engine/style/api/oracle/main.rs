include!(concat!(env!("K_ABI"), "/style.rs"));
include!(concat!(
    env!("EXACT3_DIR"),
    "/engine/wire/oracle/measure.rs"
));
#[allow(dead_code)]
mod reference {
    include!(concat!(
        env!("EXACT3_DIR"),
        "/engine/style/api/oracle/vectors.rs"
    ));
    pub fn expected(root: u32, s: &str) -> Option<String> {
        rust(root, s)
    }
    pub fn run(f: impl FnMut(u32, String)) {
        cases(f)
    }
    pub fn data(x: u32) -> String {
        row(x).to_string()
    }
}
fn k(root: u32, s: &str) -> Option<String> {
    let mut buf = vec![0; s.len()];
    let mut t = vec![0; 4 * s.len() + 4];
    let mut dst = vec![0; 8 * s.len() + 128];
    let n = ffi::style_codec(root, s.as_bytes(), &mut buf, &mut t, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    let cap = 8 * s.len() + 128;
    let empty = ffi::StyleCell {
        tag: 0,
        count: 0,
        start: 0,
        size: 0,
        value: 0,
    };
    let mut rows = vec![empty; s.len() + 2];
    let mut text = vec![0; cap];
    let mut bytes = vec![0; cap];
    let len = ffi::style_unpack(
        root,
        s.as_bytes(),
        &mut vec![0; cap],
        &mut vec![0; 4 * cap + 4],
        &mut bytes,
        &mut rows,
        &mut text,
    )
    .unwrap();
    assert_eq!(len != 0, n != 0, "{s}");
    if len != 0 {
        let got =
            ffi::style_pack(&rows, len, &text, &mut vec![0; 2 * cap], &mut bytes).unwrap() as usize;
        assert_eq!(&bytes[..got], dst, "{s}");
    }
    (n > 0).then(|| String::from_utf8(dst).unwrap())
}
include!(concat!(
    env!("EXACT3_DIR"),
    "/engine/style/api/oracle/generated.rs"
));
fn main() {
    let s = reference::data(3);
    if measure(|laser| {
        let mut n = 0;
        for _ in 0..2000 {
            let s = black_box(&s);
            let v = if laser {
                k(1, s)
            } else {
                reference::expected(1, s)
            }
            .unwrap();
            n += black_box(v).len() as u64;
        }
        n
    }) {
        return;
    }
    generated();
    let mut count = 0;
    let mut compare = |root, s: String| {
        assert_eq!(k(root, &s), reference::expected(root, &s), "{s}");
        count += 1;
    };
    reference::run(&mut compare);
    let mut seed = 719u32;
    for _ in 0..2000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = reference::data(seed);
        compare(1, s.clone());
        let mut i = seed as usize % s.len();
        while !s.is_char_boundary(i) {
            i -= 1
        }
        s.remove(i);
        compare(1, s);
    }
    println!("{count} style results matched");
}
