include!("pull_cases.rs");
fn number_vectors() {
    for (i, s) in numeric_cases().into_iter().enumerate() {
        let (tag, off, bits) = match serde_json::from_slice::<serde_json::Value>(&s) {
            Ok(serde_json::Value::Number(n)) => {
                let (tag, bits) = number_answer(&n);
                (tag, s.len(), bits)
            }
            Err(e) => {
                let (code, off) = json_error(&s, &e);
                (code, off, 0)
            }
            _ => unreachable!(),
        };
        start(i);
        println!("\tvar st: FixedArray[u32, 8]=fixed_new()");
        println!(
            "\tif base_read_number(s: {}, start: 0, edit state: st.as_mut_slice())!={tag}: return false",
            lit(&s)
        );
        println!("\tif st[0]!={off}: return false");
        if tag < 16 {
            println!(
                "\tif st[5]!={} or st[6]!={}: return false",
                bits as u32,
                bits >> 32
            );
        }
        end();
    }
}
