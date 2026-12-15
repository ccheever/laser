//! @ref LLP 0035#incremental-line-hashing — Exact3 b08a67701b07 on little-endian 64-bit hosts.
use super::*;

// The byte stream is independent of the kernel's folding of zero runs.
// Width zero skips fields absent from the corresponding Rust Option.
fn mix(mut h: u64, fields: &[u64], widths: &[usize]) -> u64 {
    assert_eq!(fields.len(), widths.len());
    for (field, &width) in fields.iter().zip(widths) {
        for &byte in &field.to_le_bytes()[..width] {
            h = (h ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }
    h
}

fn integer(n: u64) -> Val {
    Val::Int(n.into())
}

fn record(id: u32, words: &[u64]) -> Val {
    Val::Record(RecordId(id), words.iter().copied().map(integer).collect())
}

#[test]
fn partial_line_hashes_match_byte_stream() {
    let src = include_str!("../../../../examples/line_hash.lsrk");
    let mut m = elaborate_source("line_hash", &laser_syntax::compact::lower(src).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut driver = String::from("\nint main(void) { uint64_t out; Window w;\n");
    let mut h = 0xcbf29ce484222325;
    let wide = 1u64 << 45;
    let cases: &[(&str, &str, u32, &[u64], &[usize])] = &[
        (
            "glyph",
            "GlyphKey",
            0,
            &[15, 9, 3, 0x40e00000, 0, 0, 7, 8, 0, 3],
            &[4, 4, 4, 4, 4, 4, 8, 8, 4, 4],
        ),
        (
            "glyph",
            "GlyphKey",
            0,
            &[7, 4, 12, 9, 0x80000000, 0x7fc00001, wide, wide + 1, 7, 8],
            &[4, 4, 4, 4, 4, 4, 8, 8, 4, 4],
        ),
        (
            "glyph",
            "GlyphKey",
            0,
            &[7, 4, 12, 9, 0, 0x80000000, 8, 9, 7, 8],
            &[4, 4, 4, 4, 4, 4, 8, 8, 4, 4],
        ),
        (
            "glyph",
            "GlyphKey",
            0,
            &[7, 4, 12, 9, 0x7fc00001, 0, 9, 10, 7, 8],
            &[4, 4, 4, 4, 4, 4, 8, 8, 4, 4],
        ),
        (
            "glyph",
            "GlyphKey",
            0,
            &[7, 4, 12, 9, 0, 0, 10, wide, 7, 8],
            &[4, 4, 4, 4, 4, 4, 8, 8, 4, 4],
        ),
        (
            "head",
            "LineHead",
            1,
            &[5, 0, 4, 7, wide + 1, 2, 3, 4, 5, 6, 1, 1],
            &[8, 8, 8, 8, 8, 4, 4, 4, 4, 4, 1, 8],
        ),
        (
            "text",
            "TextKey",
            2,
            &[0x1f63a, wide, wide + 1, 0, 7, 8],
            &[4, 8, 8, 4, 4, 4],
        ),
        (
            "tail",
            "LineTail",
            3,
            &[1, 4, wide, 42, 7, 9, 1],
            &[8, 8, 8, 4, 4, 4, 8],
        ),
        (
            "atomic",
            "AtomicKey",
            4,
            &[7, 123, 8, wide, 1, 2, 3, 4],
            &[4, 4, 8, 8, 4, 4, 4, 4],
        ),
        (
            "head",
            "LineHead",
            1,
            &[0; 12],
            &[8, 8, 8, 8, 8, 4, 4, 4, 4, 4, 1, 8],
        ),
        (
            "tail",
            "LineTail",
            3,
            &[0, 3, 5, 7, 0, 11, 0],
            &[8, 0, 0, 0, 4, 4, 8],
        ),
    ];
    // @ref LLP 0035.002#passing-line-fields — vary one width at a time.
    // A single high bit must survive even when all the other fields fit.
    let mut edges = Vec::new();
    let max32 = u64::from(u32::MAX);
    for field in [0, 1, 6, 7] {
        for value in [0, 255, 256, 65535, 65536, max32, max32 + 1, u64::MAX] {
            if field < 2 && value > max32 {
                continue;
            }
            let mut words = [65535, 65535, max32, 0x40e00000, 0, 0, 65535, 65535, 7, 8];
            words[field] = value;
            edges.push(words);
        }
    }
    let mut cases = cases.to_vec();
    for words in &edges {
        cases.push((
            "glyph",
            "GlyphKey",
            0,
            words,
            &[4, 4, 4, 4, 4, 4, 8, 8, 4, 4],
        ));
    }
    for &(part, ty, id, words, widths) in &cases {
        let before = h;
        if part == "glyph" {
            h = mix(h, &[6], &[8]);
        }
        if part == "tail" {
            h = mix(h, &words[..4], &widths[..4]);
            h = mix(h, &[2], &[8]);
            h = mix(h, &words[4..], &widths[4..]);
        } else {
            h = mix(h, words, widths);
        }
        let name = format!("line_{part}");
        let r = PilotState::new(&m, 5000).eval_fn(&name, &mut [integer(before), record(id, words)]);
        assert!(
            matches!(&r,ExecOutcome::Return(v) if *v==integer(h)),
            "{name} {words:?}: {r:?}"
        );
        let values = words
            .iter()
            .map(|x| format!("UINT64_C({x}),"))
            .collect::<String>();
        driver.push_str(&format!(
            "{{ {ty} v={{{values}}}; if (laser_{name}(UINT64_C({before}), &v, &out) || out!=UINT64_C({h})) return 1; }}\n"
        ));
    }
    let expected = mix(h, &[2], &[8]);
    let r = PilotState::new(&m, 5000).eval_fn("line_finish", &mut [integer(h), integer(2)]);
    assert!(
        matches!(&r,ExecOutcome::Return(v) if *v==integer(expected)),
        "{r:?}"
    );
    driver.push_str(&format!(
        "if (laser_line_finish(UINT64_C({h}),2,&out) || out!=UINT64_C({expected})) return 2;\n"
    ));
    let max = u64::MAX;
    for (at, end, budget) in [
        (0, max, max),
        (max - 2, max, 1),
        (max, 1, 3),
        (2, 7, 0),
        (1, 4, max),
    ] {
        let n = end.saturating_sub(at).min(budget);
        let (stop, left) = (at + n, budget - n);
        let r = PilotState::new(&m, 5000).eval_fn(
            "line_window",
            &mut [integer(at), integer(end), integer(budget)],
        );
        assert!(
            matches!(&r,ExecOutcome::Return(v) if *v==record(5,&[stop,left])),
            "{r:?}"
        );
        driver.push_str(&format!(
            "if (laser_line_window(UINT64_C({at}),UINT64_C({end}),UINT64_C({budget}),&w) || w.stop!=UINT64_C({stop}) || w.left!=UINT64_C({left})) return 3;\n"
        ));
    }
    driver.push_str("return 0; }\n");
    run_key_driver(&mut m, &driver, "line_hash");
}
