// Same input shape for both writers. Compare the bytes before timing.
fn object_scale() {
    use std::fmt::Write;
    for count in [5000, 10000, 20000, 40000] {
        for order in ["ascending", "descending", "mixed"] {
            let mut doc = String::from("{");
            for i in 0..count {
                if i != 0 { doc.push(','); }
                let j = match order {
                    "ascending" => i, "descending" => count-1-i, _ => (i*7919)%count,
                };
                write!(doc, r#""k{j:08}":123"#).unwrap();
            }
            doc.push('}');
            let s = doc.as_bytes();
            let value = serde_json::from_slice::<Value>(s).unwrap();
            let mut tape = vec![0; s.len()];
            for pretty in [false, true] {
                let expected = if pretty { serde_json::to_vec_pretty(&value).unwrap() }
                    else { to_vec(&value).unwrap() };
                let mut dst = vec![0; expected.len()];
                let write = if pretty { base_json_pretty } else { base_json };
                assert_eq!(write(s, &mut tape, &mut dst).unwrap(), dst.len() as i64);
                assert_eq!(dst, expected);
                if !pretty && order == "ascending" {
                    let mut buf = vec![0; expected.len()];
                    bench(&format!("object{count}"), 1, || {
                        let n = write(bb(s), &mut tape, &mut dst).unwrap();
                        bb(&dst);
                        n
                    }, || {
                        let v = from_slice::<Value>(bb(s)).unwrap();
                        let mut w = &mut buf[..];
                        serde_json::to_writer(&mut w, &v).unwrap();
                        let remaining = w.len();
                        bb(&buf);
                        (buf.len()-remaining) as i64
                    });
                }
            }
        }
        println!("{count} keys, three orders, compact and pretty");
    }
}
