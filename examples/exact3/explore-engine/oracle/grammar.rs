// Deterministic generated comparison. The two private builders come from
// the pinned Rust implementation. All mutable loans are reused across cases.
include!(env!("K_BINDINGS"));
include!(env!("BUILDERS"));
#[path = "adapter/pack.rs"]
#[allow(dead_code)]
mod pack;
use exact_explore_engine::{CannotTake, HostPolicy};
use exact_model::{Command, Schedule};
use ffi::*;
const SEED: u64 = 0x45ee_2026;
fn span(m: &[u64], p: u64, n: u64) -> String {
    String::from_utf8(
        m[p as usize..][..n as usize]
            .iter()
            .map(|&x| x as u8)
            .collect(),
    )
    .unwrap()
}
fn schedule(s: &str, m: &mut Vec<u64>, d: &mut Vec<u64>) -> bool {
    let expected = Schedule::from_text(s);
    let n = loop {
        let code = ee_decode_schedule(s.as_bytes(), m, d).unwrap_or_else(|e| panic!("{s:?} {e:?}"));
        if code != 0 {
            break code;
        }
        m.resize(m.len() * 2, 0);
        d.resize(d.len() * 2, 0);
    };
    if n < 0 {
        assert_eq!(
            expected.err().unwrap_or_else(|| panic!("refused {s:?}")),
            span(m, m[5], m[6]),
            "{s:?}"
        );
        return false;
    }
    let r = expected.unwrap_or_else(|e| panic!("accepted {s:?}: {e}"));
    assert_eq!(&d[..2], &[r.scenario as u64, r.seed], "{s:?}");
    assert_eq!(n as usize, 2 + 6 * r.commands.len(), "{s:?}");
    for (row, c) in d[2..n as usize].chunks_exact(6).zip(r.commands.iter()) {
        if let Command::RestoreFrom(image) = c {
            assert_eq!(row[0], 15, "{s:?}");
            assert_eq!(span(m, row[1], row[2]), image.to_text(), "{s:?}");
        } else {
            assert_eq!(row, pack::pack(c), "{s:?}");
        }
    }
    true
}
fn integer(s: &str) -> Option<u64> {
    let x = s.parse::<f64>().ok()?;
    (x.fract() == 0.0 && (i64::MIN as f64..-(i64::MIN as f64)).contains(&x))
        .then_some(x as i64 as u64)
}
fn main() {
    let mut m = vec![0u64; 2048];
    let mut d = vec![0u64; 128];
    let mut dst = vec![0u8; 4096];
    let mut events = vec![0u32; 13 * 1000];
    let mut decoded = vec![0u8; 998];
    let mut seed = SEED;
    let mut ran = 0;
    let mut accepted = 0;
    let mut documents = 0;
    let mut restored = 0;
    let hex = |s: &str| s.bytes().map(|x| format!("{x:02x}")).collect::<String>();
    let requests = hex("exact-requests 2\n");
    let mut rows = vec![0u32; 8];
    let mut names_buf = vec![0u8; 256];
    for i in 0..1_000_000u64 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = seed >> 16;
        let word = match x % 11 {
            0 => "keep".into(),
            1 => "discard".into(),
            2 => String::new(),
            3 => "🧭€¢".into(),
            4 => "Keep ".into(),
            5 => "\tkeep\n".into(),
            6 => format!("a+{}", x % 65538),
            7 => "\r\n".into(),
            8 => "cancelSecondary".into(),
            9 => format!("{}{}", char::from(i as u8), x),
            _ => format!("a{}", x as u16),
        };
        let raw = [i as u8, 0x80, 0xff];
        let bytes = if i % 16 == 0 {
            &raw[..]
        } else {
            word.as_bytes()
        };
        let parsed = std::str::from_utf8(bytes).ok();
        let mut table = [EeEffect::default(); 4];
        let mut data = [0u8; 192];
        let key = if i % 4 == 0 { "p0" } else { &word };
        let mut expected = std::collections::BTreeMap::new();
        for (k, v) in [("p0", word.as_str()), (key, "a\n\"\u{300}"), ("p0", "")] {
            assert_eq!(
                ee_effect(&mut table, &mut data, true, k.as_bytes(), v.as_bytes(), &[]).unwrap(),
                1,
                "{k:?}"
            );
            expected.entry(k).or_insert_with(Vec::new).push(v);
        }
        let n = ee_actual_channel(&table, &data, true, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], format!("{expected:?}").as_bytes(), "{word:?}");
        let saved = table;
        assert_eq!(
            ee_effect(&mut table, &mut data, true, b"", b"", &[]).unwrap(),
            0
        );
        assert_eq!(table, saved);
        table[0] = EeEffect::default();
        assert_eq!(
            ee_effect(&mut table, &mut data, false, bytes, b"go", &raw).unwrap(),
            if parsed.is_some() { 1 } else { 2 },
            "{bytes:?}"
        );
        if let Some(k) = parsed {
            let n = ee_actual_channel(&table, &data, false, &mut dst).unwrap() as usize;
            assert_eq!(
                &dst[..n],
                format!("{:?}", [(k, "go", raw)]).as_bytes(),
                "{k:?}"
            );
        }
        let tag = ee_policy(bytes).unwrap();
        let n = ee_policy_text(tag, &mut dst).unwrap() as usize;
        let r = HostPolicy::parse(parsed.unwrap_or("?"));
        assert_eq!(tag, r.as_ref().map_or(2, |p| *p as u32), "{bytes:?}");
        assert_eq!(
            &dst[..n],
            r.map(|p| p.as_str().to_string())
                .unwrap_or_else(|e| e)
                .as_bytes(),
            "{bytes:?}"
        );
        let specials = [
            0x80000000, 0, 0x7f800000, 0xff800000, 0x7fc00042, 1, 0x80000001,
        ];
        let size = f32::from_bits(specials.get(i as usize).copied().unwrap_or(seed as u32));
        let mut metrics = EeMetrics::default();
        let mut reference = String::new();
        for (s, f) in [
            ("", size),
            (word.as_str(), -size),
            ("🧭", f32::from_bits(x as u32)),
        ] {
            reference.push_str(s);
            assert!(ee_metrics(&mut metrics, s.as_bytes(), f).unwrap());
            let expected = reference.chars().count() as f32 * size;
            assert!(
                metrics.width.is_nan() && expected.is_nan()
                    || metrics.width.to_bits() == expected.to_bits(),
                "{s:?} {size:?}"
            );
            assert_eq!(metrics.height.to_bits(), size.to_bits());
            assert_eq!(metrics.baseline.to_bits(), size.to_bits());
        }
        let width = ee_measure(bytes, size).unwrap();
        let expected = parsed.map_or(-1.0, |s| s.chars().count() as f32 * size);
        assert!(
            width.is_nan() && expected.is_nan() || width.to_bits() == expected.to_bits(),
            "{bytes:?} {size:?}"
        );
        let n = ee_cannot_take(bytes, b"reason", &mut dst).unwrap() as usize;
        let expected = parsed
            .map(|s| {
                CannotTake {
                    transition: s.into(),
                    lacks: "reason".into(),
                }
                .to_string()
            })
            .unwrap_or_default();
        assert_eq!(&dst[..n], expected.as_bytes(), "{bytes:?}");
        let n = ee_compile_error(b"Counter", bytes, &mut dst).unwrap() as usize;
        assert_eq!(
            &dst[..n],
            parsed
                .map(|s| format!("Counter: {s}"))
                .unwrap_or_default()
                .as_bytes(),
            "{bytes:?}"
        );
        let name = word.replace('\0', "_");
        let app = Fixture::ALL[(x % 10) as usize];
        let extra = [
            "a0", "activate", "disarm", "a65536", "a65535", "a-1", "a+1", "retire",
        ][(seed % 8) as usize];
        let wire = format!("{name}\0{extra}\0");
        let n = ee_controls(app as u32, wire.as_bytes(), &mut dst).unwrap() as usize;
        assert_eq!(
            &dst[..n],
            controls(app, &[&name, extra]).as_bytes(),
            "{wire:?}"
        );
        let name = format!("{word}\0{x}");
        let wire = format!("{name}\0{extra}\0");
        let ends = [(name.len() + 1) as u32, wire.len() as u32];
        let n = ee_state_key(wire.as_bytes(), &ends, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], format!("{name}\n{extra}").as_bytes(), "{wire:?}");
        let valid = parsed.is_some();
        assert_eq!(
            ee_display(&mut rows, &mut names_buf, bytes, x as u32, true).unwrap(),
            1
        );
        assert_eq!(
            ee_display(&mut rows, &mut names_buf, bytes, x as u32, false).unwrap(),
            if valid { 1 } else { 2 },
            "{bytes:?}"
        );
        assert_eq!(
            ee_node(&rows, &names_buf, bytes).unwrap(),
            if valid { x as u32 as u64 + 1 } else { 0 },
            "{bytes:?}"
        );
        let refuse = i & 1 != 0;
        let second = i & 2 != 0;
        let a = (i >> 2) as u16;
        let n = ee_action(a as u32, refuse, second, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], action(a, refuse, second).as_bytes(), "{i}");
        let n = ee_timer_name(second, refuse, &mut dst).unwrap() as usize;
        assert_eq!(
            &dst[..n],
            format!("timer-{second}-{refuse}").as_bytes(),
            "{i}"
        );
        let value = seed.rotate_left(21) as i64;
        let n = ee_reply(value, seed, second, refuse, &mut dst).unwrap() as usize;
        use exact_plan::Value::{Bool, Number};
        let record = exact_plan::Value::record(vec![
            Number(if second { 0.0 } else { value as f64 }),
            Number(seed as f64),
            Bool(second),
            Bool(refuse),
        ]);
        assert_eq!(&dst[..n], record.to_bytes(), "{seed}");
        let num = match x % 12 {
            0 => "18446744073709551616".into(),
            1 => "65536".into(),
            2 => "+65535".into(),
            3 => format!("{x}e-3"),
            4 => format!("-{x}.0"),
            5 => format!("{x}e+300"),
            6 => "-9223372036854775808".into(),
            7 => "NaN".into(),
            8 => word.clone(),
            9 => format!("+{x}"),
            10 => "0".repeat(500) + "1",
            _ => seed.to_string(),
        };
        let mut pair = [0; 3];
        let serial = if x % 5 == 0 {
            num.clone()
        } else {
            format!("timer:{num}")
        };
        let code = ee_serial(serial.as_bytes(), &mut pair).unwrap();
        let r = serial.strip_prefix("timer:").map(str::parse::<u64>);
        assert_eq!(
            code,
            match r {
                Some(Ok(_)) => 1,
                Some(Err(_)) => 2,
                None => 0,
            },
            "{serial:?}"
        );
        if let Some(Ok(v)) = r {
            assert_eq!(pair[0], v, "{serial:?}");
        }
        let slot = if x % 4 == 0 {
            format!("p{num}")
        } else {
            format!("p{}", x % 65538)
        };
        let key = slot[1..].parse::<u16>().ok();
        let expected = key.zip(integer(&num));
        let ok = ee_slot(slot.as_bytes(), num.as_bytes(), &mut pair).unwrap();
        assert_eq!(
            ok.then_some((pair[0] as u16, pair[1])),
            expected,
            "{slot:?} {num:?}"
        );
        let state = if x % 5 == 1 {
            format!("{num}/2")
        } else {
            format!("{num}/-2/0/{word}")
        };
        let parts = state.split('/').collect::<Vec<_>>();
        let content = parts.len() == 4;
        assert_eq!(ee_content(state.as_bytes()).unwrap(), content, "{state:?}");
        let expected = content
            .then(|| {
                parts[..3]
                    .iter()
                    .map(|s| integer(s))
                    .collect::<Option<Vec<_>>>()
            })
            .flatten();
        let ok = ee_state(state.as_bytes(), &mut pair).unwrap();
        assert_eq!(ok.then_some(pair.to_vec()), expected, "{state:?}");

        let cmd = match x % 32 {
            0 => format!("call post {x} {num}"),
            1 => "call Press 3 4".into(),
            2 => "drain".into(),
            3 => format!("deliver {x} 12 value {value}"),
            4 => format!("foreign 4 {seed} 2 failed {num}"),
            5 => "delay".into(),
            6 => format!("drop {seed}"),
            7 => format!("retire {num}"),
            8 => "life 3 HiddenKept".into(),
            9 => "create 0 Component 7".into(),
            10 => "suspend".into(),
            11 => "resume".into(),
            12 => "reload".into(),
            13 => "refuse".into(),
            14 => "end".into(),
            15 => "restore".into(),
            16 => {
                restored += 1;
                format!(
                    "restore-from {}",
                    hex(&format!(
                        "exact-durable 2 {x} 1 1\n0 {value}\n\n{requests}\n"
                    ))
                )
            }
            17 => format!("restore-from {num}"),
            18 => "life 1 Nope".into(),
            19 => format!("call bogus{x}"),
            20 => "deliver 1 0 other".into(),
            21 => "restore-from 0".into(),
            22 => String::new(),
            23 => "drain extra".into(),
            24 => "call".into(),
            25 => format!("bogus{x}"),
            26 => format!("call\u{a0}Resize 0 65535\r\ndrain"),
            27 => "foreign 4 3 2 failed 0".into(),
            28 => "restore-from ff".into(),
            29 => format!("call Press {x} 65536"),
            30 => "restore-from 6162".into(),
            _ => "end\nrestore\nrefuse".into(),
        };
        let s = match x % 19 {
            0 => String::new(),
            1 => format!("exact-schedule 2 {num} {seed}\n"),
            2 => format!("exact-schedule 1 0 {seed}"),
            3 => format!("exact-schedule 2 1 {seed} extra"),
            _ => format!("exact-schedule 2 {} {seed}\r\n{cmd}\n", x as u16),
        };
        accepted += usize::from(schedule(&s, &mut m, &mut d));
        let doc = match x % 13 {
            0 => format!("finding=[{{name='a{x}', host='keep'}}]"),
            1 => format!("finding = []\n# {x}"),
            2 => format!("[[finding]]\nname = {x}"),
            3 => format!("[[finding]]\nname='a{x}'\nname='b'"),
            4 => format!("[[finding]]\nname=\"\"\"\n{x}\nend\"\"\""),
            5 => format!("[[finding]]\nname=\"a{}b{x}\"", char::from(i as u8)),
            6 => format!("[[finding]]\nname=\"a\\u20AC{x}\"\n[other]\nnested=[[1],[2,3]]"),
            7 => format!("#{}\n[[finding]]\nname='a{x}'", "x".repeat(521)),
            8 => format!("[[finding]]\nname = 'a{x}'\n[[finding]]\nname = 'b'"),
            9 => format!("[[finding]]\nname='broken{x}"),
            10 => format!("other={x}"),
            11 => format!("[[finding]]\nname='a{x}'\nmore=[{{n=[1,2]}}]"),
            _ => format!("[[finding]]\nname='x{x}'\n"),
        };
        let table = toml::from_str::<toml::Value>(&doc);
        let row = (x % 3 == 0) as usize;
        let records = table
            .as_ref()
            .ok()
            .and_then(|v| v.get("finding")?.as_array());
        let text = records.and_then(|r| r.get(row)?.get("name")?.as_str());
        let expected = match records {
            Some(v) if row == v.len() => u32::MAX - 1,
            Some(v) if row == v.len() + 1 => u32::MAX - 2,
            _ => text.map_or(u32::MAX, |s| s.len() as u32),
        };
        let got = ee_findings(
            doc.as_bytes(),
            row as u32,
            0,
            &mut dst,
            &mut events,
            &mut decoded,
        )
        .unwrap();
        assert_eq!(got, expected, "{doc:?}");
        if let Some(t) = text {
            assert_eq!(&dst[..got as usize], t.as_bytes(), "{doc:?}");
            documents += 1;
        }
        ran += 1;
    }
    println!(
        "{{\"seed\":{SEED},\"cases_per_entry\":{ran},\"accepted_schedules\":{accepted},\"images_generated\":{restored},\"finding_fields\":{documents}}}"
    );
}
