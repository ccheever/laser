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

fn event_vectors() {
    for (i, s) in syntax_cases().into_iter().enumerate() {
        start(i + 100);
        println!(
            "\tvar st: FixedArray[u32, 135]=fixed_new()\n\tlet data: Slice[u8]={}",
            lit(&s)
        );
        if let Err(e) = serde_json::from_slice::<serde_json::Value>(&s) {
            let (tag, off) = json_error(&s, &e);
            println!(
                "\tvar event: u32=0\n\tlet bound=data.len+1\n\tfor i in 0..<bound:\n\t\tevent=base_pull(s: data, edit state: st.as_mut_slice())\n\t\tif event==0 or event>=16: break\n\tif event!={tag} or st[0]!={off}: return false"
            );
        } else {
            for (tag, lo, hi, _) in ranges(&s) {
                println!(
                    "\tif base_pull(s: data, edit state: st.as_mut_slice())!={tag} or st[3]!={lo} or st[4]!={hi}: return false"
                );
            }
        }
        end();
    }
}

fn ignored_vectors() {
    let deep = format!("{}null{}", "[".repeat(140), "]".repeat(140));
    for (i, s) in [
        b"1e400" as &[u8],
        b"\"\\ud800\"",
        b"\"\xff\"",
        b"\"\\u00xx\"",
        b"\"\\a\"",
        b"[1,]",
        b"[true,null,false]",
        b"truX",
        b"nulX",
        b"falsX",
        b"0",
        b"01",
        b"-",
        b"1e-",
        b"1.",
        b"-0.5E-2",
        br#"{"a":[{},1],"b":0}"#,
        b"{0:2}",
        b"{\"x\":}",
        b"\"\n\"",
        deep.as_bytes(),
    ]
    .into_iter()
    .enumerate()
    {
        start(i);
        let endpos =
            serde_json::from_slice::<serde::de::IgnoredAny>(s).map_or(-2, |_| s.len() as i64);
        println!(
            "\tvar scratch: FixedArray[u8, 140]=fixed_new()\n\tif base_ignore(s: {}, start: 0, edit stack: scratch.as_mut_slice())!={endpos}: return false",
            lit(s)
        );
        end();
    }
}
