use crate::{chain, emitting, k, options, q, random, reference, request};
use reference::{
    BakedLooks, CheckedEntity, CheckedPart, CheckedUse, Diagnostic, Fault, LookBytes, PartKind, Pos,
};
use std::collections::HashMap;

fn field(data: &mut Vec<u8>, s: &[u8]) {
    data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    data.extend(s)
}
fn output(data: Vec<u8>) {
    for b in data {
        print!("{b:02x}")
    }
    println!();
}

fn header(s: &[u8], record: bool) {
    let mut frame = vec![0; s.len() + 6];
    let status = k::st_header(s, &mut frame).unwrap();
    let expected = match request(&mut &[][..], s) {
        Err(("request", m)) if m.contains("64 MiB") => -2,
        Err(("request", _)) => -1,
        Err(("frame", _)) => s.iter().filter(|&&c| c == 32).count() as i64 + 3,
        _ => panic!("{s:?}"),
    };
    assert_eq!(status, expected, "{s:?}");
    if record {
        let mut data = vec![1];
        field(&mut data, s);
        data.extend(expected.to_le_bytes());
        if expected > 0 {
            let fields = std::str::from_utf8(s)
                .unwrap()
                .trim_end_matches('\n')
                .split(' ')
                .collect::<Vec<_>>();
            let mut n = 0;
            let ends = fields[1..]
                .iter()
                .map(|x| {
                    n += x.parse::<u32>().unwrap_or(0);
                    n
                })
                .collect::<Vec<_>>();
            for x in [u32::try_from(fields[0].len()).unwrap(), (fields[3] != "-") as u32, n]
                .into_iter()
                .chain(ends)
            {
                data.extend(x.to_le_bytes())
            }
        }
        output(data);
    }
}

fn args(words: &[&str], record: bool) {
    let mut data = vec![2];
    let args = words.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut ends = vec![];
    let mut pool = vec![];
    for word in words {
        pool.extend(word.as_bytes());
        ends.push(u32::try_from(pool.len()).unwrap());
    }
    let mut slots = [0; 7];
    let expected = if words == ["--resident"] {
        1
    } else {
        options(&args)
    };
    assert_eq!(
        k::st_args(&pool, &ends, true, &mut slots).unwrap(),
        expected as u32,
        "{words:?}"
    );
    if record {
        field(&mut data, &pool);
        data.push(u8::try_from(ends.len()).unwrap());
        for x in ends {
            data.extend(x.to_le_bytes())
        }
        data.push(expected);
        output(data);
    }
}
pub fn generate() {
    let mut seed = 683144;
    let mut total = 0;
    let flags = [
        "--bake",
        "--look-rust",
        "--look-package",
        "--looks",
        "--assets",
        "--no-assets",
        "--resident",
        "arg",
        "path",
        "",
    ];
    for i in 0..1_000_000 {
        let mut words = vec![];
        let mut line = "check".to_owned();
        for _ in 0..random(&mut seed) % 11 {
            words.push(flags[random(&mut seed) % flags.len()]);
            line.push(' ');
            line.push_str(
                ["0", "1", "0", "-", "01", "", "x", "3", "0", "0"][random(&mut seed) % 10],
            );
        }
        if i % 5 != 0 {
            line.push('\n')
        }
        let entry = format!("{}{}", ["", "a", ".", "λ", "test.scene"][i % 5],
            [".scene", ".Scene", ".scene.", "scene", "", ".x.scene"][i % 6]);
        let selected = std::path::Path::new(&entry).extension().is_some_and(|e| e == "scene");
        assert_eq!(k::st_directory(2, 1, entry.as_bytes(), i % 2 == 0).unwrap(), if selected {3} else {2}, "{entry:?}");
        let mut work = k::StWork::default();
        let n = i as u64;
        for (event, count, extra) in [(0,n,2*n), (1,n+1,0), (2,3*n,0), (0,1,3), (3,n+4,n+5)] {
            assert!(k::st_work(&mut work,event,count,extra).unwrap());
        }
        assert_eq!([work.tokens,work.values,work.nodes,work.joined,work.probes,work.near],
                   [n+1,n+1,3*n,2*n+3,n+4,n+5], "work {i}");
        header(line.as_bytes(), false);
        args(&words, false);
        let mut path = String::from(if i % 5 == 0 { "path:" } else { "bytes:" });
        let alphabet = b"0123456789AbCdEf+-?x";
        for _ in 0..random(&mut seed) % 32 {
            path.push(alphabet[random(&mut seed) % if i % 2 == 0 { 16 } else { 20 }] as char);
        }
        inline(&path, false);
        listing(i, &path);
        replies(i, &format!("{}{}", ["", "\0", "λ", "\"", "\\", "\r\n", "🙂"][i % 7], path), false);
        total += 1;
    }
    println!("{total}");
}
pub fn record() {
    for (i, text) in ["", "a", "\0", "\\", "a\n\r", "\t", "λ", "\"", "🙂", "xyz", "\u{9f}", "\u{10ffff}"].iter().enumerate() {
        replies(i, text, true);
    }
    for path in [
        "",
        "bytes",
        "bytes:",
        "bytes:01",
        "bytes:1",
        "bytes:+1",
        "bytes:faBCff",
        "bytes:ffff44-2",
        "bytes:ü",
        "path:",
    ] {
        inline(path, true)
    }
    for i in 0..256u16 {
        let s = format!("t{}λ", i as u8 as char);
        let mut b = vec![0];
        field(&mut b, s.as_bytes());
        field(&mut b, q(&s).as_bytes());
        output(b);
        header(&[i as u8, 32, 48, 32, 48, 32, 45, 10], true);
    }
    for text in [
        "",
        "check",
        "check 0 0 -\n",
        "describe 0 0 0 0 0\n",
        "bake 2 0 - 12 267\n",
        " 0 0 -\n",
        "op 1 2 3\n\n",
        "op 0  0\n",
        "op 0 - 0\n",
        "op 0 0 0 0\n",
        "op 0 0 0",
        "op 67108864 0 -\n",
        "op 67108865 0 -\n",
        "op 18446744073709551616 0 -\n",
        "op 18446744073709551615 1 -\n",
        "op 18446744073709551615 0 -\n",
    ] {
        header(text.as_bytes(), true);
    }
    for args_line in [
        "",
        "--resident",
        "desc d",
        "desc d --no-assets",
        "desc d --no-assets --no-assets",
        "desc d --bake",
        "desc d --bake b",
        "desc d --bake b --bake b",
        "desc d --assets from to --no-assets",
        "desc d --assets from to --assets a b",
        "desc d --assets",
        "desc d --look-package",
        "desc d --look-rust output --look-package pkg",
        "desc d --looks text --assets a b",
        "desc d --look-rust output",
        "desc d --bad",
        "desc d --bad x",
        "desc d --look-package pkg",
        "desc d --looks --bake",
    ] {
        args(&args_line.split_whitespace().collect::<Vec<_>>(), true);
    }
    for count in 0..=18 {
        let names = (0..count).map(|n| format!("name{n}")).collect::<Vec<_>>();
        let refs = names.iter().map(String::as_str).collect::<Vec<_>>();
        for whole in [count, if count >= 4 { 99 } else { count }] {
            let mut data = vec![3, u8::try_from(count).unwrap(), u8::try_from(whole).unwrap()];
            for name in &names {
                field(&mut data, name.as_bytes())
            }
            field(&mut data, chain(&refs, whole).as_bytes());
            output(data);
        }
        let looks = BakedLooks {
            description: 0x782812345aabf067,
            checksum: 0,
            rows: names
                .iter()
                .enumerate()
                .map(|(i, s)| LookBytes {
                    row: 133,
                    key: i as u64,
                    bytes: vec![i as u8; i],
                    spelling: s.clone(),
                })
                .collect(),
        };
        let mut b = vec![4];
        let bytes = exact_game_core::data::encode(&looks.rows);
        field(&mut b, &bytes);
        b.extend(looks.description.to_le_bytes());
        b.extend(looks.digest().to_le_bytes());
        output(b);
        let mut wire = vec![19; count];
        let mut h = exact_game_core::data::Hasher::new();
        h.bytes(&wire);
        for len in [count, count + 8, count + 8] {
            if wire.len() < len {
                wire.extend(h.finish().to_le_bytes())
            }
            let e = reference::Desc::read(&wire).err().unwrap().message;
            let mut b = vec![
                5,
                if e.contains("not an authoring") {
                    1
                } else if e.contains("not the hash") {
                    2
                } else {
                    0
                },
            ];
            field(&mut b, &wire);
            output(b);
            wire[0..len].reverse();
        }
        let names = names.join("::");
        let mut data = vec![6];
        field(&mut data, names.as_bytes());
        let past = names
            .match_indices("::")
            .nth(reference::TYPE_SEGMENTS as usize - 1);
        data.extend(
            past.map_or(names.len() as u64, |(i, _)| (i + 2) as u64 | 1 << 32)
                .to_le_bytes(),
        );
        output(data);
    }
    for bits in 0..8 {
        let d = Diagnostic {
            file: "a.scene".into(),
            pos: Pos {
                line: 1,
                col: 4294967295,
            },
            fault: Fault {
                id: "K-syntax",
                message: "x".into(),
                at: if bits & 1 != 0 {
                    "p".into()
                } else {
                    String::new()
                },
                expected: if bits & 2 != 0 {
                    "e".into()
                } else {
                    String::new()
                },
                nearest: (bits & 4 != 0).then(|| "λ".into()),
                fix: "y".into(),
            },
        };
        let mut b = vec![7, bits];
        field(&mut b, d.to_string().as_bytes());
        output(b);
    }
    for seed in 1..=32 {
        let mut r = seed;
        let mut parts = vec![];
        let mut data = vec![8, 16];
        for i in 0..16 {
            let own = random(&mut r) % 5 == 0;
            let mut uses = vec![];
            let mut direct = vec![];
            for j in i + 1..16 {
                if random(&mut r) % 5 == 0 {
                    uses.push(CheckedUse {
                        key: "key".into(),
                        part: j.to_string(),
                        parent: None,
                        before: 0,
                        record: None,
                    });
                    direct.push(j);
                }
            }
            parts.push(CheckedPart {
                kind: PartKind::Scene,
                name: i.to_string(),
                entities: if own {
                    vec![CheckedEntity {
                        key: None,
                        parent: None,
                        components: vec![],
                    }]
                } else {
                    vec![]
                },
                uses,
                rows: vec![],
                paths: vec![],
                node: None,
            });
            data.push(own as u8);
            data.push(u8::try_from(direct.len()).unwrap());
            data.extend(direct);
        }
        let by_name = parts
            .iter()
            .enumerate()
            .map(|(i, p)| (p.name.as_str(), i))
            .collect::<HashMap<_, _>>();
        let mut memo = vec![None; 16];
        for i in 0..16 {
            data.push(emitting(i, &parts, &by_name, &mut memo) as u8)
        }
        output(data);
    }
}

fn inline(path: &str, save: bool) {
    let mut buf = vec![0; path.len() / 2];
    let want = match crate::supplied(path) {
        None => -1,
        Some(Err(_)) => -2,
        Some(Ok(b)) => b.len() as i64,
    };
    let n = k::st_inline(path.as_bytes(), &mut buf).unwrap();
    assert_eq!(n, want, "{path:?}");
    let mut data = vec![9];
    if save {
        field(&mut data, path.as_bytes());
        data.extend(n.to_le_bytes());
    }
    if let Some(Ok(b)) = crate::supplied(path) {
        assert_eq!(&buf[..b.len()], b, "{path:?}");
        if save {
            data.extend(b)
        }
    }
    if save {
        output(data)
    }
}

// Use the pinned resident formatters, including Diagnostic's stock Display.
fn replies(i: usize, text: &str, save: bool) {
    let pos = Pos {
        line: if i % 2 == 0 { u32::MAX } else { u32::try_from(i).unwrap() },
        col: if i % 3 == 0 { 0 } else { 42 },
    };
    let d = Diagnostic {
        file: text.into(),
        pos,
        fault: Fault {
            id: "K-syntax", message: text.into(), at: "f.λ".into(),
            expected: String::new(), nearest: None, fix: "fix".into(),
        },
    };
    let ds = vec![d; i % 3];
    let mut pool = vec![];
    let mut rows = vec![];
    for item in &ds {
        let rendered = item.to_string();
        for field in [&item.file, item.fault.id, &item.fault.at, &item.fault.message, &rendered] {
            pool.extend_from_slice(field.as_bytes());
            rows.push(u32::try_from(pool.len()).unwrap());
        }
        rows.extend([item.pos.line, item.pos.col]);
    }
    let mut dst = [0; 2048];
    let debug = i & 4 != 0;
    let present = i & 8 != 0;
    let kind = (i % 4) as u32;
    let mut calls = [0; 3];
    assert_eq!(k::st_change_next(0,false,false,&mut calls).unwrap(),1);
    assert_eq!(k::st_change_next(1,kind==2,false,&mut calls).unwrap(),if kind==2 {4} else {2});
    if kind!=2 {
        assert_eq!(k::st_change_next(2,false,present,&mut calls).unwrap(),if present {3} else {6});
    }
    assert_eq!(calls,[1,u32::from(kind!=2),u32::from(kind!=2 && present)]);
    let path = q(text);
    let was = if present { path.clone() } else { "null".into() };
    let work = if debug {
        format!(",\"work\":{{\"rewrite\":{},\"check\":{},\"bake\":{}}}",calls[0],calls[1],calls[2])
    } else {String::new()};
    let span = u64::MAX-i as u64;
    let expected = match kind {
        0 => format!("{{\"ok\":true,\"path\":{path},\"file\":{path},\"was\":{was}}}"),
        1 => format!("{{\"ok\":true,\"path\":{path},\"file\":{path},\"text\":{path},\"span\":[{i},{span}],\"was\":{was}}}"),
        2 => format!("{{\"ok\":true,\"path\":{path},\"unchanged\":true{work}}}"),
        _ => format!("{{\"ok\":true,\"path\":{path},\"file\":{path},\"text\":{path},\"fields\":[]{work}}}"),
    };
    let s = text.as_bytes();
    let len = k::st_change(kind,s,s,s,s,present,i as u64,span,b"\"fields\":[]",if debug {&calls} else {&[]},&mut dst).unwrap();
    assert_eq!(len,expected.len() as i64);
    assert_eq!(&dst[..expected.len()],expected.as_bytes());
    let want = crate::replies::diagnostics(&ds);
    let n = k::st_diagnostics(&pool, &rows, &mut dst).unwrap();
    assert_eq!(n, i64::try_from(want.len()).unwrap(), "{i}: {text:?}");
    assert_eq!(&dst[..want.len()], want.as_bytes(), "{i}: {text:?}");
    if save {
        let mut data = vec![10, u8::try_from(rows.len()).unwrap()];
        for word in rows { data.extend(word.to_le_bytes()); }
        field(&mut data, &pool);
        field(&mut data, want.as_bytes());
        output(data);
    }
    let digest = u64::try_from(i).unwrap().wrapping_mul(0x9e3779b97f4a7c15);
    let description = !digest;
    let values = format!("[{}]", q(text));
    let mut bytes = text.as_bytes().to_vec();
    if i != 0 { bytes.extend([0, 255]); }
    let want = crate::replies::baked(&bytes, digest, description, &values).unwrap();
    let n = k::st_baked_fields(&bytes, digest, description, values.as_bytes(), &mut dst).unwrap();
    assert_eq!(n, i64::try_from(want.len()).unwrap(), "{i}: {text:?}");
    assert_eq!(&dst[..want.len()], want.as_bytes(), "{i}: {text:?}");
    if save {
        let mut data = vec![11];
        data.extend(digest.to_le_bytes());
        data.extend(description.to_le_bytes());
        field(&mut data, &bytes);
        field(&mut data, values.as_bytes());
        field(&mut data, want.as_bytes());
        output(data);
    }
}

fn listing(i: usize, prefix: &str) {
    let part = ["", ":", "::", ":::", "α::", "::α::x", "x::::", "::x:"][i % 8];
    let path = format!("{prefix}{}", part.repeat(i % 21));
    let mut seen = [0; 4];
    let mut starts = vec![0; path.len()/2];
    let mut read = [i as u64];
    let key = k::StKey { at: 0, past: path.len() as u32, major: 0, minor: 0 };
    let mut from = 0;
    let mut expected = vec![];
    let mut work = i as u64;
    while let Some(next) = path[from..].find("::") {
        work += (path.len() - from) as u64;
        expected.push(from as u32);
        from += next+2;
    }
    let n = k::st_register(path.as_bytes(), &key, &mut seen, &mut starts, &mut read).unwrap();
    assert_eq!(n, expected.len() as i64, "{path:?}");
    assert_eq!((&starts[..n as usize], read[0]), (expected.as_slice(), work), "{path:?}");
    assert_eq!(k::st_register(path.as_bytes(), &key, &mut seen, &mut starts, &mut read).unwrap(), -1, "{path:?}");
    assert_eq!(read[0], work, "{path:?}");
}
