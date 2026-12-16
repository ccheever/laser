use exact_loop::{
    defects::{Record, QUALIFIED},
    units::Unit,
};
use sha2::{Digest, Sha256};
include!("execution_reference.rs");

// Exercise the two cache entries as a pair. The oracle uses the private
// functions copied verbatim from the pin and the original Record serializer.
fn executions() {
    let mut unit: Unit = toml::from_str("check='true'\ngate=false\n").unwrap();
    let mut seed = 0x5eed53u64;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 32) as usize) % n
    };
    let mut n = 0;
    let mut payload = vec![0; 16384];
    let mut scratch = vec![0; 16384];
    let mut reason = vec![0; 16384];
    let mut dst = vec![0; 32768];
    let mut words = [0; 5];
    let mut answer = [0; 5];
    let parts = [
        "", "snow 雪", "a\n\n", "é\\z", "\0", "\"", " \t", "other", "probe", "\r\n",
    ];
    let vectors = std::env::args().nth(1).as_deref() == Some("vectors");
    for i in 0..if vectors { 16 } else { iterations() } {
        let phase = if i == 0 { 3 } else { next(4) };
        let label = ["requirements", "build preparation", "preparation", "check"][phase];
        let flags = if i == 0 { 112 } else { next(256) as u32 };
        let code = [0, -1, i32::MIN, 77, 1, i32::MAX][next(6)];
        let configured = if i == 0 || next(2) == 0 { code } else { 77 };
        unit.unavailable_exit = (flags & 32 != 0).then_some(configured);
        let mut part = || parts[next(parts.len())].to_string();
        let d = Defect {
            id: part(),
            class: part(),
            platform: part(),
            unit: part(),
            seed: part(),
            expect: part(),
            awaited: None,
        };
        let prefix = d.witness_prefix();
        let mut data = format!("{}{}\n", prefix, part()).into_bytes();
        data.push(i as u8);
        data.extend_from_slice(format!("\n{prefix}x{}\r\n", d.expect).as_bytes());
        let check = (flags & 64 != 0).then_some(data.clone());
        let mut log = part();
        if i % 31 == 0 {
            log.insert_str(0, "interrupted");
        }
        if i % 997 == 0 && !vectors {
            log = "雪".repeat(2001);
        }
        let cleanup = part();
        let output = if flags & 1 != 0 {
            Err(log.clone())
        } else {
            Ok(Output {
                success: flags & 4 != 0,
                timed_out: flags & 2 != 0,
                code: (flags & 16 != 0).then_some(code),
                log: log.clone(),
                ..Output::default()
            })
        };
        let mut r = classify_run(label, &unit, output, check, flags & 8 != 0);
        if flags & 128 != 0 {
            r.interrupted = true;
            r.unavailable = None;
            r.failure = Some(match r.failure {
                Some(a) => format!("{a}; {cleanup}"),
                None => cleanup.clone(),
            });
        }
        let count = ffi::lo_defects_capture(
            phase as u32,
            flags,
            code,
            configured,
            log.as_bytes(),
            &data,
            cleanup.as_bytes(),
            &mut words,
            &mut payload,
        )
        .unwrap();
        let context = || {
            format!("i={i} phase={phase} flags={flags} code={code} unavailable={configured} log={log:?} cleanup={cleanup:?} data={data:?}")
        };
        let failure = r.failure.as_deref().unwrap_or("");
        let digest = r.digest.as_deref().unwrap_or("");
        let opt = |x: Option<i32>| x.map_or(u64::MAX, |v| v as u32 as u64);
        let state = u64::from(r.failure.is_some())
            + 2 * u64::from(r.interrupted)
            + 4 * u64::from(r.unavailable.is_some())
            + 8 * u64::from(r.check_bytes.is_some());
        assert_eq!(
            words,
            [
                state,
                opt(r.exit),
                opt(r.unavailable),
                failure.len() as u64,
                r.check_bytes.as_ref().map_or(0, |v| v.len() as u64)
            ],
            "{}",
            context()
        );
        assert_eq!(
            count,
            (failure.len() + digest.len()) as u64,
            "{}",
            context()
        );
        assert_eq!(
            &payload[..count as usize],
            format!("{failure}{digest}").as_bytes(),
            "{}",
            context()
        );
        let mut fields = [u64::MAX; 7];
        let mut text = vec![];
        for (f, s) in
            fields
                .iter_mut()
                .zip([&d.id, &d.class, &d.platform, &d.unit, &d.seed, &d.expect])
        {
            *f = (text.len() as u64) << 32 | s.len() as u64;
            text.extend_from_slice(s.as_bytes());
        }
        let (status, err) = judge(&d, &r);
        let tag = ["qualified", "refused", "interrupted", "unavailable"]
            .iter()
            .position(|&s| s == status)
            .unwrap()
            + 4;
        let line = r
            .check_bytes
            .as_deref()
            .and_then(|b| witness(b, &prefix, &d.expect));
        let rec = Record {
            id: d.id,
            unit: d.unit,
            seed: d.seed,
            platform: d.platform,
            status: status.into(),
            witness: line,
            exit: r.exit,
            revision: "rev".into(),
            tree: "tree".into(),
            output_sha256: r.digest.clone(),
        };
        let expected = serde_json::to_string(&rec).unwrap() + "\n";
        if vectors {
            println!(
                "{}",
                serde_json::json!([
                    phase,
                    flags,
                    code,
                    configured,
                    log,
                    data,
                    cleanup,
                    fields,
                    text,
                    words,
                    format!("{failure}{digest}"),
                    tag,
                    err,
                    expected
                ])
            );
        }
        let result = ffi::lo_defects_emit(
            1 + (i as u32 & 1),
            &fields,
            &text,
            b"rev",
            b"tree",
            &words,
            &payload[..count as usize],
            &data,
            &mut answer,
            &mut scratch,
            &mut reason,
            &mut dst,
        )
        .unwrap();
        assert_eq!(result, 0, "{} {rec:?}", context());
        assert_eq!(answer[3], tag as u64, "{} {rec:?}", context());
        assert_eq!(answer[4], opt(r.unavailable), "{} {rec:?}", context());
        assert_eq!(
            &reason[..answer[1] as usize],
            err.unwrap_or_default().as_bytes(),
            "{} {rec:?}",
            context()
        );
        assert_eq!(
            &dst[..answer[2] as usize],
            expected.as_bytes(),
            "{} {rec:?}",
            context()
        );
        n += 1;
    }
    if !vectors {
        println!("{n}");
    }
}
