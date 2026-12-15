include!("native/fx.rs");

fn main() {
    let mut checked = 0;
    let mut wrong = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut buf = [0; 4];
        let src = c.encode_utf8(&mut buf).as_bytes();
        for upper in [false, true] {
            let mut out = [0; 16];
            let n = ffi::base_case(src, upper, &mut out).unwrap();
            let expected: String = if upper { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
            if n != expected.len() as i64 || &out[..expected.len()] != expected.as_bytes() {
                if wrong < 5 { eprintln!("U+{:04X} upper={upper} expected={expected:?} got={out:?}", c as u32); }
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
        rows.extend([0,(59-i)%6,0,0,0,0,i%10+1,0]);
    }
    let mut order = [0; 60];
    let admitted = ffi::fx_admission(&rows, &[], 25, 100, &mut order).unwrap();
    let costs = order.map(|idx| rows[idx as usize*8+6]);
    eprintln!("mappings={checked} wrong={wrong} decimal={decimal} wide={wide} admitted={admitted} first={:?}", &costs[..10]);
    assert_eq!((wrong,decimal,wide,admitted), (0,0,16385,3));
    assert_eq!(&costs[..10], &[10,6,2,8,4,10,6,2,8,4]);
    assert_eq!(bytes,src);
    println!("{checked}");
}
