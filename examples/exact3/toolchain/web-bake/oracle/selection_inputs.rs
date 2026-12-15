// Test-only access to private parser types from the pinned crate.
#![allow(dead_code)]
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/selection.rs"));
mod k {
    include!(concat!(env!("WB_DIR"), "/abi/wb.rs"));
}
fn main() {
    let mut seed = 0xbabe21u32;
    let mut counts = [0u32; 12];
    let mut a = [0; 2048];
    let mut b = [0; 256];
    let mut spans = [0; 4];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed;
        let kind = ["lib", "rlib", "cdylib", "bin"][i % 4];
        let mode = (i / 4 % 2) as u32;
        let json = format!(
            r#"{{"workspace_root":"test","packages":[{{"edition":"2021","name":"p","targets":[{{"kind":["test","{kind}"],"src_path":"f{x}\u2603"}}],"dependencies":[]}}]}}"#
        );
        let metadata: Metadata = serde_json::from_str(&json).unwrap();
        let pkg = &metadata.packages[0];
        let expected = pkg.entry(if mode == 0 {
            &["cdylib"]
        } else {
            &["lib", "rlib"]
        });
        let status =
            k::wb_metadata(json.as_bytes(), b"p", b"", mode, &mut a, &mut b, &mut spans).unwrap();
        counts[usize::from(status != 0)] += 1;
        if let Ok(path) = expected {
            assert_eq!(status, 0, "{json}");
            assert_eq!(
                &a[..spans[0] as usize],
                path.to_str().unwrap().as_bytes(),
                "{json}"
            );
            assert_eq!(&b[..spans[1] as usize], pkg.edition.as_bytes(), "{json}");
        } else {
            assert_eq!(status, 5, "{json}")
        }

        let prefix = ["", "lib::", "a::b::"][i % 3];
        let suffix = ["", ",", ",stateless", ",invalid"][i / 3 % 4];
        let ctor = if i % 7 == 0 { "Other" } else { "T" };
        let arguments = format!("{prefix}T{x}, /*{x}*/ {prefix}{ctor}{x}{suffix}");
        let code = format!("exact_logic_abi::export!({arguments});");
        let expected = syn::parse_str::<Export>(&arguments);
        let status = k::wb_export_type(code.as_bytes(), &mut spans).unwrap();
        counts[2 + usize::from(status != 0)] += 1;
        assert_eq!(
            status,
            match expected {
                Err(_) => 4,
                Ok(e) if e.ty != e.ctor => 5,
                Ok(e) if e.ty.segments.len() > 2 => 6,
                Ok(e) => {
                    assert_eq!(
                        &code[spans[0] as usize..spans[1] as usize],
                        prefix.trim_end_matches("::"),
                        "{code}"
                    );
                    assert_eq!(
                        &code[spans[2] as usize..spans[3] as usize],
                        e.ty.segments.last().unwrap().ident.to_string(),
                        "{code}"
                    );
                    0
                }
            },
            "{code}"
        );

        let arm = match i % 9 {
            0 => format!("_=>{x}"),
            1 => format!("\"x\" if true=>{x}, _=>0"),
            2 => format!("\"x\"=>{x},\"x\"=>0,_=>0"),
            3 => format!("\"x\"=>{x}"),
            4 => format!(r##"r#"x"#=>{x}, _=>0"##),
            5 => format!(r#""\x78"=>{x}, _=>0"#),
            6 => format!(r#""\u{{7_8}}"=>{x}, _=>0"#),
            7 => format!(r#""\x79"=>0, "x"=>{x}, _=>0"#),
            _ => format!("\"other\"=>0,\"x\"=>{x}, _=>0"),
        };
        let s=format!("use exact_runner::{{Value, DataError, DataSource}}; struct D; impl DataSource for D {{fn query(&mut self,name:&str,args:&[Value])->Result<Value,DataError>{{match name {{{arm}}}}}}}");
        let file = syn::parse_file(&s).unwrap();
        let ty = syn::parse_str("D").unwrap();
        let expected = project(file, &ty, &BTreeSet::from(["x".into()]));
        let got = k::wb_project(s.as_bytes(), b"D", b"x\0", &mut a, &mut spans).unwrap();
        counts[4 + usize::from(got != 0)] += 1;
        match expected {
            Ok(text) => {
                assert_eq!(got, 0, "{s}");
                assert_eq!(&a[..spans[0] as usize], text.as_bytes(), "{s}");
            }
            Err(e) => {
                assert_ne!(got, 0, "{s}");
                let n = k::wb_dispatch(got, b"", &mut a).unwrap();
                assert_eq!(&a[..n as usize], e.detail.as_bytes(), "{s}");
                assert_eq!(e.source.as_deref(), Some("x"));
                assert_eq!(spans[1], 0, "{s}");
            }
        }
        let name = format!("十{}{}", char::from_u32(x % 0x110000).unwrap_or('\0'), x);
        let mut r = Refusal::new("id", name.clone());
        if i % 2 == 0 {
            r = r.at(&name);
        }
        let expected = if i % 3 == 0 {
            format!("{r:?}")
        } else {
            serde_json::to_string(&r).unwrap()
        };
        let len = k::wb_refusal(
            b"id",
            name.as_bytes(),
            name.as_bytes(),
            r.source.is_some(),
            u32::from(i % 3 == 0),
            &mut a,
        )
        .unwrap();
        assert_eq!(&a[..len as usize], expected.as_bytes(), "{name:?}");
        counts[6] += 1;
        // Mutate the wire, including tags, lengths, depth and every
        // truncation point. The record and list consume two depth levels.
        use exact_plan::Value as V;
        // Compare exactly the prefix that precedes the requested children.
        let (kind, payload, text, value, children) = match i % 8 {
            0 => (0, 0, "", V::Unit, 0),
            1 => (1, (x >> 31) as u64, "", V::Bool(x >> 31 != 0), 0),
            2 => (2, 0, "", V::NONE, 0),
            3 => (3, 0, "", V::some(V::Unit), 1),
            4 => {
                let bits = ((x as u64) << 32) | x as u64;
                (4, bits, "", V::Number(f64::from_bits(bits)), 0)
            }
            5 => (5, 0, name.as_str(), V::str(&name), 0),
            kind => {
                let n = x as usize % 11;
                let items = vec![V::Unit; n];
                let v = if kind == 6 {
                    V::record(items)
                } else {
                    V::list(items)
                };
                (kind as u32, n as u64, "", v, n)
            }
        };
        let wire = value.to_bytes();
        let expected = &wire[..wire.len() - children];
        let action = k::wb_wire(kind, payload, text.as_bytes(), &mut a[..expected.len()]).unwrap();
        assert_eq!(
            action,
            ((children as u64) << 32) | expected.len() as u64,
            "{value:?}"
        );
        assert_eq!(&a[..expected.len()], expected, "{value:?}");
        counts[10] += 1;
        let mut input = V::record(vec![V::str(&name), V::list(vec![V::Unit])]).to_bytes();
        input.pop();
        match i % 12 {
            0 => input.push((i / 12) as u8),
            1 => input.extend([2, 1, 0, 0, 0, x as u8]),
            2 => input.extend([7, 2, 0, 0, 0, 4, 5, 1, x as u8]),
            3 => {
                input.extend(std::iter::repeat_n(5, (x % 69) as usize));
                input.push(3);
            }
            4 => {
                input.push(0);
                input.extend(((x as u64) << 32).to_le_bytes());
            }
            5 => input.extend([6, 0, 0, 0, 0, 3]),
            6 => input.extend([6, 0, 0, 0, 0]),
            7 => input.truncate((x as usize) % input.len()),
            8 => input.extend([2, 255, 255, 255, 255]),
            9 => {
                input.push(4);
                let j = (x as usize) % input.len();
                input[j] = (x >> 16) as u8;
            }
            10 => input.extend([1, x as u8]),
            _ => input.extend(V::str(&name).to_bytes()),
        }
        let expected = match V::from_bytes(&input) {
            Ok(V::Record(items)) => match &*items {
                [name, V::List(_)] => name
                    .as_str()
                    .map(|s| ((s.len() as u64) << 32) | 10)
                    .unwrap_or(0),
                _ => 0,
            },
            _ => 0,
        };
        let span = k::wb_answer(&input).unwrap();
        counts[8 + usize::from(span == 0)] += 1;
        assert_eq!(span, expected, "{input:?}");
    }
    println!("{counts:?}");
}
