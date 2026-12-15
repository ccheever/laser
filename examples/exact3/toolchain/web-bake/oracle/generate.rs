// Generated boundary inputs complement the small three-arm traces.
use exact_plan::Value;
use exact_web_bake::{Module, Work};
use std::hint::black_box;
include!(concat!(env!("WB_DIR"), "/abi/wb.rs"));

fn random(n: &mut u32) -> u32 {
    *n = n.wrapping_mul(1664525).wrapping_add(1013904223);
    *n
}
fn leb(buf: &mut Vec<u8>, mut x: u32) {
    while x >= 128 {
        buf.push((x as u8) | 128);
        x >>= 7;
    }
    buf.push(x as u8);
}
fn main() {
    let mut seed = 0x848751u32;
    let mut counts = [0; 8];
    let mut output = [0u8; 256];
    let mut msg = vec![0u8; 4096];
    let mut ctx = [0u64; 2];
    let mut data = Vec::new();
    for i in 0..1_000_000 {
        let x = random(&mut seed);
        let y = random(&mut seed);
        // Build arguments are a sorted set. Include common prefixes,
        // empty names, duplicate names, Unicode and interior zeros.
        let names = ["", "a", "a\0", "十", "b", "a", "aaa", "a十", "zz"];
        let mut text = Vec::new();
        let mut ends = vec![0];
        let mut items = Vec::new();
        for j in 0..(i % 17) {
            let name = names[(x.rotate_left(j as u32) as usize) % names.len()];
            items.push(name);
            text.extend_from_slice(name.as_bytes());
            ends.push(text.len() as u32);
        }
        let mut ids = vec![0; items.len()];
        let n = wb_sources(&text, &ends, &mut ids).unwrap();
        let actual: Vec<_> = ids[..n as usize]
            .iter()
            .map(|&i| items[i as usize])
            .collect();
        let sorted = items
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(actual, sorted.into_iter().collect::<Vec<_>>(), "{items:?}");
        counts[6] += 1;
        data.clear();
        data.resize((x % 8) as usize, 5);
        let tag = if i % 5 == 0 {
            (i / 5) as u8
        } else {
            (y % 8) as u8
        };
        data.push(tag);
        match tag {
            0 => data.extend_from_slice(&(((x as u64) << 32) | y as u64).to_le_bytes()),
            1 => data.push(x as u8),
            2 | 6 | 7 => {
                let bytes = y.to_le_bytes();
                data.extend_from_slice(&(if i % 4 == 0 { x } else { x % 6 }).to_le_bytes());
                data.extend_from_slice(&bytes);
            }
            5 => data.push(3),
            _ => {}
        }
        if i % 7 == 0 {
            data.truncate(y as usize % data.len());
        }
        let oracle = Value::from_bytes(&data);
        let code = wb_request(&data, false, &mut ctx).unwrap();
        counts[usize::from(code != 0)] += 1;
        match oracle {
            Ok(_) => assert_eq!(code, 0, "{data:?}"),
            Err(e) => {
                assert_ne!(code, 0, "{data:?}");
                let n = wb_error(code, ctx[0], ctx[1], &mut output).unwrap();
                assert_eq!(
                    &output[..n as usize],
                    format!("Expected exactly one plan value: {e:?}").as_bytes(),
                    "{data:?}"
                );
            }
        }
        data.clear();
        data.extend_from_slice(b"\0asm\x01\0\0\0\x05\0\x01");
        let flags = [0u8, 1, 1, 1, 1, 1, 1, 1][i % 8];
        data.push(flags);
        let low = x % 1026;
        leb(&mut data, low);
        if flags == 1 {
            let max = match i % 8 {
                1 => y % 1026,
                2 => low,
                3 => 1024,
                4 => 1025,
                _ => y,
            };
            leb(&mut data, max);
        }
        data[9] = (data.len() - 10) as u8;
        let rust = Module::compile(&data, &Work::default());
        let mut index = vec![0u32; wb_words(data.len() as u32).unwrap() as usize];
        let code = wb_compile(&data, &mut index, &mut msg).unwrap();
        counts[2 + usize::from(code != 0)] += 1;
        match rust {
            Ok(_) => assert_eq!(code, 0, "{data:?}"),
            Err(e) => {
                let n = wb_id(code, &mut output).unwrap();
                assert_eq!(&output[..n as usize], e.id.as_bytes(), "{data:?}");
                let n = wb_error(code, 0, 0, &mut msg).unwrap();
                assert_eq!(&msg[..n as usize], e.detail.as_bytes(), "{data:?}");
            }
        }
        let part = match i % 8 {
            0 => format!("null"),
            1 => format!("{x}"),
            2 => format!("[{x},false]"),
            3 => format!("{{\"name\":{x}}}"),
            4 => "\"\"".into(),
            5 => format!("\"{x}\\u00{:02x}\\n\"", y & 255),
            _ => format!("\"十{x}\""),
        };
        let mut json =
            format!("{{\"a\":[{{}},1],\n\"rust\":{{\"module\":{{\"package\":{part}}}}}}}")
                .into_bytes();
        if i % 9 == 0 {
            json.truncate(y as usize % json.len());
        }
        if i % 13 == 0 && !json.is_empty() {
            let at = x as usize % json.len();
            json[at] = 0xff;
        }
        let got = wb_package(&json, &mut output).unwrap();
        let parsed = serde_json::from_reader::<_, serde_json::Value>(json.as_slice());
        counts[4 + usize::from(parsed.is_err())] += 1;
        let mut message = [0u8; 256];
        let end = wb_json_error(&json, &mut message).unwrap() as usize;
        let expected = parsed
            .as_ref()
            .err()
            .map(ToString::to_string)
            .unwrap_or_default();
        assert_eq!(
            std::str::from_utf8(&message[..end]).unwrap(),
            expected,
            "{json:?}"
        );
        match parsed {
            Ok(doc) => match doc["rust"]["module"]["package"].as_str() {
                None => assert_eq!(got, 0, "{json:?}"),
                Some(pkg) => {
                    assert_eq!(got, pkg.len() as u32 + 1, "{json:?}");
                    assert_eq!(&output[..pkg.len()], pkg.as_bytes());
                }
            },
            Err(_) => assert_eq!(got, u32::MAX, "{json:?}"),
        }
    }
    println!("{:?}", black_box(counts));
}
