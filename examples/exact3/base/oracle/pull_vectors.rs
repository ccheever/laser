include!("pull_cases.rs");
fn number_vectors() {
    start(99);
    for n in [
        -4294967295i64,
        -2147483649,
        -2147483648,
        2147483647,
        2147483648,
        4294967295,
    ] {
        println!("\tif base_jscale({n})!={}: return false", n as i32);
    }
    end();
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
        br#""\u+abc""#,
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

fn bulk_vectors() {
    let cases = upstream().into_iter().collect::<Vec<_>>();
    for (i, chunk) in cases.chunks(64).enumerate() {
        let mut bytes = vec![];
        for s in chunk {
            let (code, cursor) = match serde_json::from_slice::<serde_json::Value>(s) {
                Ok(_) => (0, s.len()),
                Err(e) => json_error(s, &e),
            };
            bytes.extend((s.len() as u32).to_le_bytes());
            bytes.push(code as u8);
            bytes.extend((cursor as u32).to_le_bytes());
            bytes.extend(s);
        }
        start(i);
        println!("\treturn base_corpus_cases({})", lit(&bytes));
    }
    for batch in 0..100 {
        let first = batch * 1000;
        let mut answers = vec![];
        for x in first..first + 1000 {
            let s = format!("{}.{:04}e-{:02}", x / 10000, x % 10000, x % 100);
            let n = serde_json::from_str::<serde_json::Number>(&s).unwrap();
            assert!(n.is_f64());
            answers.extend(n.as_f64().unwrap().to_le_bytes());
        }
        start(batch + 1000);
        println!(
            "\treturn base_bulk_numbers(first: {first}, answers: {})",
            lit(&answers)
        );
    }
}

// This derive supplies only independent Rust answers. The K fixture
// pulls the same stream and dispatches the unknown field itself.
fn typed_vectors() {
    #[derive(serde::Deserialize)]
    struct Known { id: u8 }
    let mut i=100;
    for n in [0,1,125,126,127,128,129,200,512,1024] {
        for (open,close) in [("[","]"),(r#"{"k":"#, "}") ] {
            for broken in [false,true] {
                let s = format!(r#"{{"x":{}0{},"id":7}}"#,open.repeat(n),
                                close.repeat(n-usize::from(broken && n>0)));
                let value=serde_json::from_str::<serde_json::Value>(&s)
                    .map_or_else(|e|json_error(s.as_bytes(),&e).0, |_|0);
                let id=serde_json::from_str::<Known>(&s).map_or(-2,|v|v.id as i64);
                start(i);
                i+=1;
                println!("\tlet doc: Slice[u8]={}\n\tvar stack: FixedArray[u8, 1024]=fixed_new()",lit(s.as_bytes()));
                println!("\tif value_fixture(doc)!={value}: return false");
                println!("\tif typed_fixture(s: doc, edit stack: stack.as_mut_slice().take_mut({n}))!={id}: return false");
                if n>0 && !broken {
                    println!("\tif typed_fixture(s: doc, edit stack: stack.as_mut_slice().take_mut({}))!=-1: return false",n-1);
                }
                end();
            }
        }
    }
}
