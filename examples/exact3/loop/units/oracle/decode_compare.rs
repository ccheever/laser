// Each input starts from a pinned declaration or a sample and receives
// one to three edits at character boundaries: a deleted range, an
// inserted TOML token, or a repeated or dropped line. Rust's parse_unit
// and the K decoder must give the same unit or the same refusal bytes.
pub fn lo_decode_compare() -> (usize, usize) {
    const TOKENS: &[&str] = &[
        "=", "[", "]", "\"", "'", "\n", " ", "#", ",", "{", "}", ".", "\\", "\t", "\r\n",
        "true", "false", "0", "1", "-1", "1.5", "0x10", "1e3", "nan", "inf", "\"\"", "''",
        "\"\"\"", "é", "\\u00e9", "check", "gate", "paths", "awaited", "[awaited]",
        "[[awaited]]", "reason", "until", "diagnostic", "platform", "\"linux\"", "\"macos\"",
        "readings_ms", "[0, 0, 0, 0, 0]", "budget_ms", "requires", "package", "unknown",
        "hourly_seconds", "max_format_files", "simulator_slots", "unavailable_exit",
        "measured_ms", "exclusive", "prebuilt", "publishes", "builds", "warm", "daily",
    ];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tables/units");
    let mut files: Vec<_> = std::fs::read_dir(&root).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    let mut corpus: Vec<String> = files.iter().map(|p| std::fs::read_to_string(p).unwrap()).collect();
    corpus.extend(lo_decode_samples().into_iter().map(str::to_owned));
    let mut seed = 0x5eed_dec0_u64;
    let mut next = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize
    };
    let file = "loop/tables/units/sample.toml";
    let mut differ = 0usize;
    let mut deferred = 0usize;
    for _ in 0..1_000_000 {
        let mut text = corpus[next() % corpus.len()].clone();
        for _ in 0..1 + next() % 3 {
            let at = |t: &String, k: usize| {
                let mut i = k % (t.len() + 1);
                while !t.is_char_boundary(i) {
                    i -= 1;
                }
                i
            };
            match next() % 4 {
                0 => {
                    let a = at(&text, next());
                    let b = at(&text, a + 1 + next() % 16);
                    text.replace_range(a..b.max(a), "");
                }
                1 | 2 => {
                    let a = at(&text, next());
                    text.insert_str(a, TOKENS[next() % TOKENS.len()]);
                }
                _ => {
                    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
                    if !lines.is_empty() {
                        let i = next() % lines.len();
                        if next() % 2 == 0 {
                            lines.insert(i, lines[i]);
                        } else {
                            lines.remove(i);
                        }
                    }
                    text = lines.concat();
                }
            }
        }
        let expected = lo_decode_json(&parse_unit(file, &text));
        let actual = lo_decode_json(&lo_decode_port(file, &text));
        if actual != expected {
            // The vendored reader converts scalars while reading. Count
            // those refusals separately and fail on any other difference.
            let reader = actual["error"].as_str().and_then(|e| e.trim_end().rsplit('\n').next()).is_some_and(|line| {
                ["floating-point number overflowed", "integer number overflowed", "u64 value was too large"].contains(&line)
                    || (line.starts_with("invalid type: integer `") && line.ends_with("expected any valid TOML value"))
            });
            if reader {
                deferred += 1;
            } else {
                eprintln!("DIFFER {text:?}\n  rust {expected}\n  k    {actual}");
                differ += 1;
            }
        }
    }
    assert_eq!(differ, 0, "decode differs on {differ} inputs");
    (1_000_000, deferred)
}
