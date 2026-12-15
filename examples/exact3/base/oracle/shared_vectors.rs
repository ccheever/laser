fn radix() {
    for (i, x) in [0, 9, 10, 15, 16, 255, 0xabcdef, seed(42), u64::MAX]
        .into_iter()
        .enumerate()
    {
        start(i);
        println!("\tvar buf: FixedArray[u8, 24]=fixed_new()");
        let c = [b'0', b'9', b'A', b'F', b'a', b'f', b'/', b'G', 255][i];
        let n = (c as char).to_digit(16).unwrap_or(16);
        println!("\tif base_nibble({c})!={n}: return false");
        let q = [
            "0000", "aF90", "FFFF", "abc", "x111", "001g", "000+", "D800", "fff0",
        ][i];
        let expected = if q.len() == 4 {
            u32::from_str_radix(q, 16).unwrap_or(65536)
        } else {
            65536
        };
        println!("\tif base_hex4(s: b\"_{q}\", at: 1)!={expected}: return false");
        for upper in [false, true] {
            let c = char::from_digit(n, 16).unwrap_or('\0');
            let c = if upper { c.to_ascii_uppercase() } else { c } as u8;
            println!("\tif base_hex_digit(n: {n}, upper: {upper})!={c}: return false");
            let s = if upper {
                format!("_{x:016X}")
            } else {
                format!("_{x:03}")
            };
            println!(
                "\tbuf[0]=95\n\tif base_padded(x: {x}, hex: {upper}, upper: {upper}, width: {}, at: 1, edit dst: buf.as_mut_slice())!={}: return false",
                if upper { 16 } else { 3 },
                s.len()
            );
            bytes("buf", s.as_bytes());
        }
        end();
    }
}
