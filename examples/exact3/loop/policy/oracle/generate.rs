use exact_loop::owners::Owners;
use exact_loop::pieces::{ceilings, transition, validate};
use toml::{Table, Value};
include!(concat!(env!("POLICY_BUILD"), "/bounds.rs"));
mod k {
    include!(concat!(env!("POLICY_BUILD"), "/abi/policy.rs"));
}

fn string(bytes: &[u8], word: u64) -> &str {
    let a = (word >> 32) as usize;
    std::str::from_utf8(&bytes[a..a + word as u32 as usize]).unwrap()
}
fn main() {
    let mut t = [0; 1024];
    let mut b = [0; 1024];
    let mut events = [0; 1024];
    let mut rows = [0; 1024];
    let mut raw = [0; 1024];
    let mut dst = [0; 1024];
    let mut bounds = [0; 3];
    let mut seed = 0x5ed3b64du32;
    let mut total = [0u32; 5];
    let mut errors = [0u32; 5];
    for _ in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed as usize;
        let eol = if x & 1 == 0 { "\n" } else { "\r\n" };
        let path = [
            "abc", "a/./b", "a//", "../a", "a/b", "é", "a.b", "x", "leaf",
        ][x % 9];
        let op = (x / 9) % 13;
        let owner = if op == 2 { "\u{3000}" } else { "team" };
        let prose = if op == 5 { "true" } else { "false" };
        let mut s = format!(
            "[[owner]]{eol}owner='{owner}'{eol}path='{path}/{seed}'{eol}prose={prose}{eol}"
        );
        match op {
            0 => s.push_str("[[shared]]\nfile='a*'\narray='copy'\nkey='path'"),
            1 => s.push_str("extra=1"),
            3 => s.push_str("prose=true"),
            4 => s.push_str(&s.clone()),
            6 => s = format!("owner=[{{owner='x',path='leaf/{seed}'}}]"),
            7 => s.push_str("[[owner]]\npath='z'"),
            8 => s.push_str("path=['x']"),
            9 => s.push_str("[[owner]]\nowner=1\npath='z'"),
            10 => s.push_str("[[owner]]\nowner='x'\npath='other'"),
            _ => {}
        }
        let r = k::lo_policy_parse(
            s.as_bytes(),
            &mut events,
            &mut raw,
            &mut rows,
            &mut b,
            &mut t,
            &mut dst,
        )
        .unwrap();
        match Owners::parse(&s) {
            Ok(v) => {
                assert_eq!(r, 0, "{s:?}");
                assert_eq!(
                    (t[0], t[1]),
                    (v.owner.len() as u64, v.shared.len() as u64),
                    "{s:?}"
                );
                for (i, o) in v.owner.iter().enumerate() {
                    assert_eq!(string(&raw, t[i + 2]), o.path, "{s:?}");
                    assert_eq!(string(&raw, t[i + 2 + v.owner.len()]), o.owner, "{s:?}");
                    assert_eq!(t[i + 2 + 2 * v.owner.len()], o.prose as u64, "{s:?}");
                }
                let shared = serde_json::to_value(&v.shared).unwrap();
                for (i, row) in shared.as_array().unwrap().iter().enumerate() {
                    let start = 2 + 3 * v.owner.len() + 3 * i;
                    assert_eq!(string(&raw, t[start]), row["file"]);
                    assert_eq!(string(&raw, t[start + 1]), row["array"]);
                    assert_eq!(string(&raw, t[start + 2]), row["key"]);
                }
            }
            Err(msg) => {
                assert_eq!(r, (1 << 32) + msg.len() as u64, "{s:?} {msg}");
                assert_eq!(string(&dst, r as u32 as u64), msg, "{s:?}");
                errors[0] += 1;
            }
        }
        total[0] += 1;
        let mut row = format!("ceiling={seed}{eol}");
        match op {
            0 => row.push_str("grow=[[2,'a'],[-3,'b']]\n"),
            1 => row.push_str("grow=[[-4294967296,'x']]\n"),
            2 => row.push_str("grow=[[1,' ']]\n"),
            3 => row.push_str("grow=[[2,'x'],[2,'x']]\n"),
            4 => row.push_str("grow=[]\n"),
            5 => row.push_str("grow=[['1',1]]\n"),
            6 => row.push_str("ceiling=2\n"),
            7 => row.push_str("grow=[\n [3,'''a\nb'''],\n]\n"),
            8 => row.push_str("grow=[[3,'x',4]]\n"),
            9 => row.push_str("metadata={key=[true,false]}\n"),
            _ => {}
        }
        let s = format!(
            "[seconds]{eol}{row}[shared_writers]\nceiling=1\n[measured_seconds]\nceiling=0"
        );
        let r = k::lo_policy_bounds(
            b"f",
            s.as_bytes(),
            &mut t,
            &mut b,
            &mut events,
            &mut raw,
            &mut bounds,
            &mut dst,
        )
        .unwrap();
        match replay_bounds("f", &s) {
            Ok(v) => {
                assert_eq!(r, 0, "{s:?}");
                assert_eq!(bounds, v.map(|x| x as u64), "{s:?}");
            }
            Err(msg) => {
                assert_eq!(r, (1 << 32) + msg.len() as u64, "{s:?} {msg}");
                assert_eq!(string(&dst, r as u32 as u64), msg, "{s:?}");
                errors[1] += 1;
            }
        }
        total[1] += 1;
        let old = if x & 2 == 0 {
            ""
        } else {
            "[[piece]]\npath='leaf'\nceiling=5\n"
        };
        let s = format!("[[piece]]\npath='leaf'\n{row}");
        for mode in 1..=3 {
            let answer = match mode {
                1 => validate(&s).map(|_| String::new()),
                2 => ceilings(&s).map(|m| format!("leaf\0{}\0", m["leaf"])),
                _ => transition(old, &s).map(|_| String::new()),
            };
            let r = k::pt_run(
                mode,
                old.as_bytes(),
                s.as_bytes(),
                b"",
                b"",
                b"",
                &mut t,
                &mut b,
                &mut events,
                &mut raw,
                &mut dst,
            )
            .unwrap();
            let bad = answer.is_err();
            let want = answer.unwrap_or_else(|e| e);
            assert_eq!(r, ((bad as u64) << 32) + want.len() as u64, "{s:?} {want}");
            assert_eq!(string(&dst, r as u32 as u64), want, "{s:?}");
            total[mode as usize + 1] += 1;
            errors[mode as usize + 1] += bad as u32;
        }
    }
    let mut unicode = 0;
    for n in 0..=0x10ffffu32 {
        if char::from_u32(n).is_none() {
            continue;
        }
        let doc = format!("[[owner]]\npath=\"/\\U{n:08X}\"\nowner='o'");
        let expected = Owners::parse(&doc).unwrap_err();
        let code = k::lo_policy_parse(
            doc.as_bytes(),
            &mut events,
            &mut raw,
            &mut rows,
            &mut b,
            &mut t,
            &mut dst,
        )
        .unwrap();
        assert_eq!(
            code,
            (1 << 32) + expected.len() as u64,
            "{doc:?} {expected}"
        );
        assert_eq!(string(&dst, code as u32 as u64), expected, "{doc:?}");
        unicode += 1;
    }
    println!("{{\"inputs\":{total:?},\"refusals\":{errors:?},\"path_scalars\":{unicode}}}");
}
