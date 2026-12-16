// Independent protocol oracle. The real Rust producers are compared by
// observe.rs in the per-case run. These cases vary the leased row IDs.
include!("abi/compile.rs");
const NONE: u32 = u32::MAX;
fn next(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

fn main() {
    let emit = std::env::args().nth(1).is_some();
    let mut seed = 0x61e3d2c5;
    let mut checked = 0;
    for i in 0..if emit { 96 } else { 1_000_000 } {
        let mode = i % 4;
        let text = mode == 0;
        let warned = mode == 3;
        let mapping = next(&mut seed) & 1 != 0;
        let mapped = mapping && !text;
        let path = if text { NONE } else { next(&mut seed) % NONE };
        let source = if mode == 1 || warned {
            NONE
        } else {
            next(&mut seed) % NONE
        };
        let stages: &[u32] = match mode {
            0 => &[12, 13, 14, 15, 16, 17, 18, 19],
            2 => &[11],
            _ => &[10, 11],
        };
        let steps = (next(&mut seed) as usize) % (stages.len() + 1);
        let mut history = Vec::new();
        let mut observed = source;
        for &stage in &stages[..steps] {
            let value = next(&mut seed) % NONE;
            if matches!(stage, 10 | 12) {
                observed = value;
            }
            history.extend([stage, value, next(&mut seed) % NONE]);
        }
        let count = if steps == 0 { 0 } else { next(&mut seed) % 5 };
        let finished = count != 0 || steps == stages.len();
        let syntax = finished && next(&mut seed) % 4 == 0;
        let nw = if finished { next(&mut seed) % 6 } else { 0 };
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        for j in 0..count + nw {
            let mut row = [0; 6];
            for field in &mut row {
                *field = next(&mut seed) % NONE;
            }
            if next(&mut seed) & 1 == 0 {
                row[4] = NONE;
            }
            if j < count {
                errors.extend(row);
            } else {
                warnings.extend(row);
                warnings.push(next(&mut seed) % 3);
            }
        }
        let published = if text { count.min(1) } else { count };
        let mut ranked = warnings.chunks_exact(7).collect::<Vec<_>>();
        ranked.sort_by_key(|r| r[6]);
        if syntax || !warned {
            ranked.clear();
        }
        let mut plan = NONE;
        let mut map = NONE;
        let stage = if count > 0 {
            if matches!(stages[steps - 1], 10 | 12) {
                observed = source;
            }
            1
        } else if finished {
            plan = history[steps * 3 - 2];
            if mapped {
                map = history[steps * 3 - 1];
            }
            0
        } else {
            stages[steps]
        };
        let mut expected = vec![
            stage,
            mapped.into(),
            (!text && !warned).into(),
            warned.into(),
            observed,
            plan,
            map,
            published,
            ranked.len() as u32,
        ];
        expected.extend_from_slice(&errors[..6 * published as usize]);
        for w in ranked {
            expected.extend_from_slice(&w[..6]);
        }
        if emit {
            println!("{path} {source} {warned} {mapping} {syntax}|{history:?}|{errors:?}|{warnings:?}|{expected:?}");
            continue;
        }
        let mut dst = [0; 64];
        let short = i % 7 == 0;
        let cap = expected.len() - usize::from(short);
        let actual = cli_v_compile_turn(
            path,
            source,
            warned,
            mapping,
            &history,
            &errors,
            &warnings,
            syntax,
            &mut dst[..cap],
        );
        if actual != Ok(if short { -1 } else { cap as i64 }) || (!short && dst[..cap] != expected) {
            panic!("case {i} {path} {source} {warned} {mapping} {syntax} {history:?} {errors:?} {warnings:?} want {expected:?} got {actual:?} {:?}",&dst[..cap]);
        }
        checked += 1;
    }
    if !emit {
        println!("{checked}");
    }
}
