mod loans {
    use super::k;
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/splice.rs"));
}
mod k {
    include!(env!("LANE_ABI"));
}
mod value {
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/value.rs"));
}
mod reader {
    use super::k;
    use std::io::{self, BufRead};
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/reader.rs"));
}
use exact_session_host::{read_reply, splice_range, stage::Stage};
use serde_json::{json, Value};
// Oracle only. Stored is private and flattens the public Lease.
#[derive(serde::Serialize, serde::Deserialize)]
struct Stored {
    #[serde(flatten)]
    lease: exact_session_host::lease::Lease,
    token: String,
}
fn main() {
    let mut x = 0x9337abcd73152465u64;
    let mut dst = vec![0; 16384];
    let mut timing = vec![0; 32768];
    let limits = [
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        -0.0,
        1.8e305,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    let mut count = 0;
    for i in 0..1_000_000u32 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let name = match x % 8 {
            0 => "".to_owned(),
            1 => format!("a\n\t\u{1f}{i}"),
            2 => format!("é🛠️{x}"),
            3 => format!("\"\\\0{x}"),
            _ => format!("a{x}"),
        };
        let q = serde_json::to_string(&name).unwrap();
        let t = match (x >> 8) % 5 {
            0 => u64::MAX,
            1 => 0,
            _ => x,
        };
        let simple = format!(r#"{{"name":{q},"started_at_ms":{t}}}"#);
        let m = k::host_stage_json(name.as_bytes(), t, &mut dst).unwrap();
        assert_eq!(
            &dst[..m as usize],
            serde_json::to_vec(&Stage {
                name: name.clone(),
                started_at_ms: t
            })
            .unwrap(),
            "{i}"
        );
        let n = (x >> 18) as usize;
        let bad = [
            "null",
            "false",
            "-0",
            "-1",
            "1e-2",
            "1e400",
            "true",
            "3.0",
            r#""\uDC00""#,
            r#""\uD801""#,
            "[0]",
            "{}",
            "1x",
            r#""a\tb""#,
            "18446744073709551616",
            "01",
            "1.",
            "tru",
            "2e+",
            "-",
        ];
        let val = bad[n % bad.len()];
        let mut s = match i % 20 {
            0 | 1 => format!("[\n {q}, {t} ]"),
            2 => format!(r#"{{"other":[null,{{"k":"v"}}],"started_at_ms":{t},"n\u0061me":{q}}}"#),
            3 => format!(r#"{{"name":{q},"name":{q}}}"#),
            4 => format!(r#"{{"name":{q}}}"#),
            5 => format!("[{q},{val}]"),
            6 => format!(r#"{{"name":{val},"started_at_ms":{t}}}"#),
            7 => format!("[{q}]"),
            8 => format!(r#"{{"name":{q},"started_at_ms":{val}}}"#),
            9 => format!("[{q},{t},true]"),
            10 => format!("{simple} trailing"),
            11 => format!(" \n {val}"),
            13 => format!(
                r#"{{"name":{q},"x":{}0{},"started_at_ms":{t}}}"#,
                "[".repeat(n % 300),
                "]".repeat(n % 300)
            ),
            14 => format!(r#"{{"name":{q},"x":"\ud800","started_at_ms":{t}}}"#),
            15 => format!(r#"{{"name":{q},"started_at_ms":{t},}}"#),
            _ => simple,
        }
        .into_bytes();
        if i % 20 == 12 {
            s.truncate(n % (s.len() + 1));
        }
        if i % 20 == 16 {
            s.insert(9, (i / 20) as u8)
        }
        let mut time = [0];
        let size = k::host_stage_read(&s, &mut dst, &mut time).unwrap();
        match serde_json::from_slice::<Stage>(&s) {
            Ok(v) => {
                assert!(size >= 0, "{i} {s:?}");
                assert_eq!(
                    (&dst[..size as usize], time[0]),
                    (v.name.as_bytes(), v.started_at_ms),
                    "{i} {s:?}"
                )
            }
            Err(e) => {
                assert!(size < 0, "{i} {s:?}");
                let l = k::host_stage_issue(&s, &mut dst).unwrap();
                assert_eq!(
                    std::str::from_utf8(&dst[..l as usize]).unwrap(),
                    e.to_string(),
                    "{i} {s:?}"
                )
            }
        }
        let manifest = match i % 4 {
            0 => format!(r#"{{"forma":"z","forma":{q},"v":[{x}]}}"#).into_bytes(),
            1 => format!(r#"{{"f\u006frma":{q}}}"#).into_bytes(),
            _ => s.clone(),
        };
        let beside = x & 256 == 0;
        let obj = serde_json::from_slice::<Value>(&manifest).ok();
        let want = obj
            .as_ref()
            .and_then(|v| v.get("forma")?.as_str())
            .or(beside.then_some("app.forma"));
        let m = k::host_design(&manifest, beside, &mut dst).unwrap();
        assert_eq!(
            (m >= 0).then(|| &dst[..m as usize]),
            want.map(str::as_bytes),
            "{i} {manifest:?}"
        );
        let a = format!("{name}\né{x}");
        let b = format!("{name}ê{x}");
        assert_eq!(loans::range(&a, &b), splice_range(&a, &b));
        assert_eq!(
            loans::changed(&a, &b),
            exact_session_host::BuildInput::changed("x", &a, &b).map(|v| v.range.unwrap())
        );
        let span = k::host_splice(a.as_bytes(), b.as_bytes()).unwrap();
        assert_eq!(
            (span >> 32) as usize..span as u32 as usize,
            splice_range(&a, &b),
            "{i} {a:?}"
        );
        let mut lines = [vec![], vec![]];
        let mut bufs = [&s[..], &s[..]];
        let ra = read_reply(&mut bufs[0], &mut lines[0]).unwrap();
        let rb = reader::read_reply(&mut bufs[1], &mut lines[1]).unwrap();
        assert_eq!((ra, &lines[0], bufs[0]), (rb, &lines[1], bufs[1]), "{i}");
        let value = |bits: u64| {
            limits
                .get((bits % 32) as usize)
                .copied()
                .unwrap_or_else(|| f64::from_bits(bits))
        };
        let elapsed = value(x);
        let epoch = value(x.rotate_left(29));
        let work = json!({(name.clone()):[false,true,null,{"s":x,"v":x as i64,"f":value(x.rotate_right(17)), "raw": f64::from_bits(x)}]});
        let mut bytes = vec![];
        value::pack(&mut bytes, &work);
        let l = k::host_work(&bytes, &mut dst).unwrap();
        assert_eq!(
            &dst[..l as usize],
            serde_json::to_vec(&work).unwrap(),
            "{i} {work:?}"
        );
        let row = json!({"stage":name,"work":work,"ms":elapsed*1000.,"end":epoch*1000.});
        let len = k::host_timing_json(
            name.as_bytes(),
            &dst[..l as usize],
            elapsed,
            epoch,
            &mut timing,
        )
        .unwrap();
        assert!(len >= 0, "timing refusal {i} {x}");
        assert_eq!(
            &timing[..len as usize],
            format!("{row}\n").as_bytes(),
            "timing {i} {x}"
        );
        let lease = exact_session_host::lease::Lease {
            resource: name.clone(),
            holder: exact_session_host::lease::Holder {
                session: format!("{i}"),
                app: q.clone(),
                pid: x as u32,
                process: format!("pid {t}"),
            },
            taken_at_ms: x,
            expires_at_ms: (x & 256 != 0).then_some(t),
            alive: x & 512 != 0,
        };
        let record = Stored {
            lease,
            token: format!("{name}-token"),
        };
        let mut data = serde_json::to_vec(&record).unwrap();
        let v = &record.lease;
        let h = &v.holder;
        let l = k::host_store(
            v.resource.as_bytes(),
            h.session.as_bytes(),
            h.app.as_bytes(),
            h.pid,
            h.process.as_bytes(),
            x,
            v.expires_at_ms.is_some(),
            v.expires_at_ms.unwrap_or(0),
            v.alive,
            record.token.as_bytes(),
            &mut dst,
        )
        .unwrap();
        assert_eq!(&dst[..l as usize], data, "{i}");
        match i % 9 {
            0 => data.truncate(n % data.len()),
            1 => data.insert(13, (i / 9) as u8),
            2 => {
                data.splice(1..1, br#""a":[{},[]],"#.iter().copied());
            }
            3 => {
                data.splice(1..1, br#""token":"duplicate","#.iter().copied());
            }
            4 => {
                data.splice(1..1, br#""resource":"duplicate","#.iter().copied());
            }
            _ => (),
        }
        let mut slots = [0; 10];
        let status = k::host_load(&data, &mut dst, &mut slots).unwrap();
        match serde_json::from_slice::<Stored>(&data) {
            Err(_) => assert_eq!(status, -2, "{i} {data:?}"),
            Ok(row) => {
                assert!(status >= 0, "{i} {data:?}");
                let h = &row.lease.holder;
                for (slot, want) in slots.iter().zip([
                    &row.lease.resource,
                    &row.token,
                    &h.session,
                    &h.app,
                    &h.process,
                ]) {
                    let at = (slot >> 32) as usize;
                    assert_eq!(
                        &dst[at..at + *slot as u32 as usize],
                        want.as_bytes(),
                        "{i} {data:?}"
                    )
                }
                assert_eq!(
                    &slots[5..],
                    &[
                        h.pid as u64,
                        row.lease.taken_at_ms,
                        row.lease.expires_at_ms.unwrap_or(0),
                        row.lease.alive as u64,
                        row.lease.expires_at_ms.is_some() as u64
                    ],
                    "{i} {data:?}"
                )
            }
        }
        count += 1;
    }
    for key in [
        "lease_load",
        "lease_store",
        "stage_read",
        "stage_json",
        "design",
        "splice",
        "read_reply",
        "work",
        "timing_json",
    ] {
        println!("{key} {count}")
    }
}
