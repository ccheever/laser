include!(concat!(env!("TMPDIR"), "/native/fx.rs"));

fn main() {
    let mut checked = 0;
    let mut wrong = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut buf = [0; 4];
        let src = c.encode_utf8(&mut buf).as_bytes();
        for upper in [false, true] {
            let mut out = [0; 16];
            let n = ffi::base_case(src, upper, &mut out).unwrap();
            let expected: String = if upper {
                c.to_uppercase().collect()
            } else {
                c.to_lowercase().collect()
            };
            if n != expected.len() as i64 || &out[..expected.len()] != expected.as_bytes() {
                if wrong < 5 {
                    eprintln!(
                        "U+{:04X} upper={upper} expected={expected:?} got={out:?}",
                        c as u32
                    );
                }
                wrong += 1;
            }
            checked += 1;
        }
    }
    let mut bytes = vec![0; 16385];
    let decimal = ffi::fx_shader(&[], &[], b"1.0f32", 0, &mut bytes).unwrap();
    let src = vec![b'a'; bytes.len()];
    let wide = ffi::fx_shader(&[], &[], &src, 0, &mut bytes).unwrap();
    let mut rows = vec![];
    for i in 0..60 {
        rows.extend([0, (59 - i) % 6, 0, 0, 0, 0, i % 10 + 1, 0]);
    }
    let mut order = [0; 60];
    let admitted = ffi::fx_admission(&rows, &[], 25, 100, &mut order).unwrap();
    let costs = order.map(|idx| rows[idx as usize * 8 + 6]);
    eprintln!("mappings={checked} wrong={wrong} decimal={decimal} wide={wide} admitted={admitted} first={:?}", &costs[..10]);
    assert_eq!((wrong, decimal, wide, admitted), (0, 0, 16385, 3));
    assert_eq!(&costs[..10], &[10, 6, 2, 8, 4, 10, 6, 2, 8, 4]);
    assert_eq!(bytes, src);
    // The local path removes two spans, types numeric literals and then
    // shortens identifiers. The destination can be smaller than the input.
    let sampling = b"fn exact_track_started fn exact_track_past fn exact_track_ease fn exact_track_units fn exact_track_f32 ";
    let mix = "dimensions + ";
    let prefix = "fn exact_track_started fn exact_track_ease fn exact_track_f32 ";
    let decl = "velocity + 1.0f32 ".repeat(8192);
    let joined = format!("{mix}{prefix}{}", "velocity + 1.0f ".repeat(8192));
    let expected = exact_game_fx::minify::compact::<180000>(&joined, true);
    let mut dst = vec![0; expected.1];
    let len = ffi::fx_shader(mix.as_bytes(), sampling, decl.as_bytes(), 2, &mut dst).unwrap();
    assert_eq!(len as usize, expected.1);
    assert_eq!(dst, &expected.0[..expected.1]);
    dst.pop();
    assert_eq!(
        ffi::fx_shader(mix.as_bytes(), sampling, decl.as_bytes(), 2, &mut dst),
        Ok(0)
    );
    println!("{checked}");
}
