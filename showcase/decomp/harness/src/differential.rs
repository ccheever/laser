// [inferred] Exact byte comparison, with raw-reference discrepancies classified by the contract.
use crate::{
    Arm, Pack,
    decode::{Error, decode},
    quote, run as invoke,
};
use std::{collections::BTreeMap, fs};

#[derive(Default)]
struct Stats {
    dump: Option<crate::spec_dump::Dump>,
    cases: usize,
    calls: usize,
    accepted: usize,
    guard_calls: usize,
    raw_gaps: BTreeMap<String, usize>,
    examples: BTreeMap<String, String>,
}
fn guards(src: &[u8], cap: usize, s: &mut Stats) -> Result<(), String> {
    if s.dump.is_some() {
        return Ok(());
    }
    for at_end in [false, true] {
        let source = crate::guard::Guarded::new(src, at_end);
        let mut expected_out = vec![0; cap];
        let expected = decode::<15>(src, &mut expected_out);
        for arm in [
            Arm::Rust,
            Arm::Safe,
            Arm::Strict,
            Arm::O3,
            Arm::O0,
            Arm::Words,
            Arm::Words2,
        ] {
            let mut dest = crate::guard::Guarded::new(&vec![0xa5; cap], at_end);
            let result = invoke(arm, source.bytes(), dest.bytes_mut(), 0);
            s.guard_calls += 1;
            if arm == Arm::Safe && expected.is_err() && result >= 0 {
                continue;
            }
            if (result >= 0) != expected.is_ok()
                || expected
                    .is_ok_and(|n| result != n as i32 || dest.bytes()[..n] != expected_out[..n])
            {
                return Err(format!("guard-page result differs for {}", arm.name()));
            }
        }
    }
    Ok(())
}
fn pattern(kind: usize, i: usize) -> u8 {
    match kind {
        0 => 0,
        1 => 255,
        2 => (i.wrapping_mul(73) ^ i.wrapping_mul(i + 19)) as u8,
        _ => i as u8,
    }
}
fn one(src: &[u8], cap: usize, label: &str, patterns: usize, s: &mut Stats) -> Result<(), String> {
    s.cases += 1;
    if let Some(dump) = &mut s.dump {
        return dump.one(src, cap, label);
    }
    let mut expected_out = vec![0; cap];
    let expected = decode::<15>(src, &mut expected_out);
    if expected.is_ok() {
        s.accepted += 1;
    }
    for p in 0..patterns {
        let align = (s.cases * 7 + p * 11) % 32;
        let pad = p % 4;
        let slack = (p / 4) % 4;
        let mut source: Vec<u8> = (0..align + src.len() + 64)
            .map(|i| pattern(pad, i))
            .collect();
        source[align..align + src.len()].copy_from_slice(src);
        let before = source.clone();
        let mut raw_result = -1;
        for arm in [
            Arm::Rust,
            Arm::Safe,
            Arm::Strict,
            Arm::O3,
            Arm::O0,
            Arm::Words,
            Arm::Words2,
        ] {
            let mut dest: Vec<u8> = (0..align + cap + 64).map(|i| pattern(slack, i)).collect();
            let sentinel = dest.clone();
            let result = invoke(
                arm,
                &source[align..align + src.len()],
                &mut dest[align..align + cap],
                0,
            );
            s.calls += 1;
            if dest[..align] != sentinel[..align] || dest[align + cap..] != sentinel[align + cap..]
            {
                return Err(format!(
                    "{label}: {} wrote outside capacity (p={p},align={align})",
                    arm.name()
                ));
            }
            if source != before {
                return Err(format!("{label}: source changed"));
            }
            if arm == Arm::Safe {
                raw_result = result;
            }
            let acceptance = (result >= 0) == expected.is_ok();
            let bytes = match expected {
                Ok(n) => result == n as i32 && dest[align..align + n] == expected_out[..n],
                Err(_) => result < 0,
            };
            if acceptance && bytes {
                continue;
            }
            if arm == Arm::Safe && result >= 0 && expected.is_err() {
                let key = format!("{:?}", expected.unwrap_err());
                // [inferred] EndConditions includes either ending rule masked by spare capacity.
                if !matches!(expected, Err(Error::OffsetZero | Error::EndConditions)) {
                    return Err(format!(
                        "{label}: unexpected raw acceptance ({key}), cap {cap}, src {src:?}"
                    ));
                }
                *s.raw_gaps.entry(key.clone()).or_default() += 1;
                s.examples.entry(key).or_insert_with(|| {
                    format!(
                        "{label}; cap={cap}; src={:02x?}; raw={result}",
                        &src[..src.len().min(80)]
                    )
                });
                continue;
            }
            return Err(format!(
                "{label}: {} disagreement p={p} align={align}, expected={expected:?}, result={result}, raw={raw_result}, cap={cap}, src={:02x?}",
                &arm.name(),
                &src[..src.len().min(80)]
            ));
        }
    }
    Ok(())
}

// [inferred] Eight final literals permit even a four-byte final match under
// the strict twelve-byte last-match-start rule. Seed bytes distinguish periods.
fn overlap_block(offset: usize, length: usize) -> Vec<u8> {
    let mut b = vec![((offset.min(15) << 4) | (length - 4).min(15)) as u8];
    if offset >= 15 {
        b.push((offset - 15) as u8);
    }
    b.extend((0..offset).map(|i| (i * 73 + i * i + 19) as u8));
    b.extend((offset as u16).to_le_bytes());
    if length >= 19 {
        b.push((length - 19) as u8);
    }
    b.push(0x80);
    b.extend(b"lastLIT!");
    b
}

// [observed] Supplied 1.10.0 raw safe masks four final literals with spare
// capacity. Pin its return codes and bytes independently of the strict decoder.
fn directed_endings(s: &mut Stats) -> Result<(), String> {
    for final_literals in [4usize, 5] {
        let mut src = vec![0x1f, b'x', 1, 0, 0, (final_literals << 4) as u8];
        src.extend(&b"abcde"[..final_literals]);
        let mut bytes = vec![b'x'; 20];
        bytes.extend(&b"abcde"[..final_literals]);
        for cap in [24, 25, 26, 100] {
            let label = if final_literals == 4 {
                "directed four final literals (raw spare-capacity exception)"
            } else {
                "directed five final literals"
            };
            let mut out = vec![0xa5; cap];
            let raw = invoke(Arm::Safe, &src, &mut out, 0);
            let expected_raw = if cap == 24 { -6 } else { bytes.len() as i32 };
            if raw != expected_raw || (raw >= 0 && out[..bytes.len()] != bytes) {
                return Err(format!(
                    "{label}: raw={raw}, expected={expected_raw}, cap={cap}"
                ));
            }
            let strict = decode::<15>(&src, &mut out);
            if final_literals == 4 {
                if strict != Err(Error::EndConditions) {
                    return Err(format!(
                        "{label}: expected strict ending refusal, got {strict:?}"
                    ));
                }
            } else if cap < bytes.len() {
                if strict.is_ok() {
                    return Err(format!("{label}: expected strict capacity refusal"));
                }
            } else if strict != Ok(bytes.len()) || out[..bytes.len()] != bytes {
                return Err(format!("{label}: strict output differs at cap={cap}"));
            }
            one(&src, cap, label, 16, s)?;
            guards(&src, cap, s)?;
        }
    }
    Ok(())
}

pub fn run(list: &str) -> Result<(), String> {
    run_inner(list, None)
}

// [inferred] Export the exact same logical cases, once per input/capacity pair.
pub fn dump(list: &str, directory: &str) -> Result<(), String> {
    run_inner(list, Some(directory))
}

fn run_inner(list: &str, directory: Option<&str>) -> Result<(), String> {
    let mut s = Stats::default();
    if let Some(directory) = directory {
        s.dump = Some(crate::spec_dump::Dump::new(directory)?);
    }
    for line in fs::read_to_string(list)
        .map_err(|e| e.to_string())?
        .lines()
        .filter(|x| !x.is_empty())
    {
        let (path, raw_path) = line
            .split_once('\t')
            .ok_or("LIST lines must be PACK<TAB>ORIGINAL")?;
        let pack = Pack::read(path)?;
        let raw = fs::read(raw_path).map_err(|e| e.to_string())?;
        let mut pos = 0;
        for (index, b) in pack.blocks.iter().enumerate() {
            let mut out = vec![0; b.decoded];
            let n = decode::<15>(&b.src, &mut out)
                .map_err(|e| format!("generated block rejected: {e:?}"))?;
            if raw.get(pos..pos + n) != Some(&out) {
                return Err("generated block differs from corpus".into());
            }
            pos += n;
            // [inferred] All blocks get every padding/slack combination. The large O0 cost is intentional.
            one(&b.src, b.decoded, &format!("{path}:{index}"), 16, &mut s)?;
            one(
                &b.src,
                b.decoded.saturating_sub(1),
                "every block capacity one short",
                16,
                &mut s,
            )?;
            if index == 0 || index + 1 == pack.blocks.len() {
                guards(&b.src, b.decoded, &mut s)?;
                one(
                    &b.src,
                    b.decoded.saturating_sub(1),
                    "capacity one short",
                    16,
                    &mut s,
                )?;
                for cut in [0, 1, 2, b.src.len() / 2, b.src.len().saturating_sub(1)] {
                    if cut < b.src.len() {
                        one(&b.src[..cut], b.decoded, "corpus truncation", 16, &mut s)?;
                    }
                }
            }
        }
        if pos != raw.len() {
            return Err("decoded corpus size differs".into());
        }
    }
    let mut small = vec![
        (vec![0], 0),
        (vec![0], 16),
        (vec![1], 0),
        (vec![1], 16),
        (vec![], 32),
    ];
    for lit in [1usize, 4, 5, 12, 14, 15, 16, 31, 64] {
        let mut b = vec![(lit.min(15) << 4) as u8];
        if lit >= 15 {
            b.push((lit - 15) as u8);
        }
        b.extend((0..lit).map(|x| x as u8));
        small.push((b, lit));
    }
    for off in [0usize, 1, 2, 3, 4, 7, 8, 15, 16, 17, 31, 32] {
        let lit = off.max(1);
        for ml in [4usize, 7, 8, 18, 19, 33, 260] {
            let mut b = vec![((lit.min(15) << 4) as u8) | ((ml - 4).min(15) as u8)];
            if lit >= 15 {
                b.push((lit - 15) as u8);
            }
            b.extend((0..lit).map(|x| x as u8));
            b.extend([off as u8, 0]);
            if ml >= 19 {
                let mut x = ml - 19;
                while x >= 255 {
                    b.push(255);
                    x -= 255;
                }
                b.push(x as u8);
            }
            b.push(0x50);
            b.extend(b"abcde");
            small.push((b, lit + ml + 5));
        }
    }
    for (b, cap) in &small {
        guards(b, *cap, &mut s)?;
        one(b, *cap, "small seed", 16, &mut s)?;
        one(b, cap + 64, "small seed with larger capacity", 16, &mut s)?;
        for cut in 0..b.len() {
            one(&b[..cut], *cap, "exhaustive small truncation", 16, &mut s)?;
        }
        // [inferred] Every byte position, all 255 alternative byte values, no random sampling.
        let mut flipped = b.clone();
        for i in 0..b.len() {
            for x in 0u16..=255 {
                if x as u8 == b[i] {
                    continue;
                }
                flipped[i] = x as u8;
                one(
                    &flipped,
                    *cap,
                    "exhaustive single-byte substitution",
                    16,
                    &mut s,
                )?;
                one(
                    &flipped,
                    cap + 64,
                    "exhaustive single-byte substitution with larger capacity",
                    16,
                    &mut s,
                )?;
            }
            flipped[i] = b[i];
        }
    }
    directed_endings(&mut s)?;
    // [inferred] The last case encodes >2^32 bytes with ~16 MiB of extensions.
    // The 1 GiB contract rejects before an accumulator can overflow a machine word.
    for n in [16usize, 257, 4096, 65537, 16_843_010] {
        let mut b = vec![0xf0];
        b.extend(std::iter::repeat_n(255, n));
        b.push(0);
        one(
            &b,
            1024,
            "literal length exceeds capacity/32-bit accumulation",
            16,
            &mut s,
        )?;
        b[0] = 0x1f;
        b.insert(1, b'x');
        b.insert(2, 1);
        b.insert(3, 0);
        one(&b, 1024, "match length exceeds capacity", 16, &mut s)?;
    }
    // [inferred] Every requested offset/length, at exact successful capacity,
    // spare capacity, and a match ending exactly at capacity or one byte past.
    for off in 1..=64 {
        for len in 4..=80 {
            let b = overlap_block(off, len);
            for cap in [off + len + 8, off + len + 72, off + len, off + len - 1] {
                one(&b, cap, "directed offset 1..64 / length 4..80", 16, &mut s)?;
                guards(&b, cap, &mut s)?;
            }
        }
    }
    if let Some(dump) = s.dump {
        return dump.finish(s.cases);
    }
    let gaps = s
        .raw_gaps
        .iter()
        .map(|(k, v)| format!("{}:{}", quote(k), v))
        .collect::<Vec<_>>()
        .join(",");
    let examples = s
        .examples
        .iter()
        .map(|(k, v)| format!("{}:{}", quote(k), quote(v)))
        .collect::<Vec<_>>()
        .join(",");
    println!(
        "{{\"cases\":{},\"calls\":{},\"guard_calls\":{},\"accepted_cases\":{},\"unexpected_disagreements\":0,\"raw_reference_disagreement_calls\":{{{gaps}}},\"examples\":{{{examples}}},\"patterns\":\"4 input padding x 4 output initialization/slack; rotating 0..31 alignment\",\"contract\":\"strict blocks; raw API exceptions explicitly retained; b-strict includes preflight\"}}",
        s.cases, s.calls, s.guard_calls, s.accepted
    );
    Ok(())
}

#[cfg(test)]
mod words_tests {
    use super::*;

    #[test]
    fn ending_conditions_with_spare_capacity() {
        directed_endings(&mut Stats::default()).unwrap();
    }

    #[test]
    fn shortcut_next_token_covers_every_nibble_pair() {
        // First match takes the shortcut. Every possible next token then tests
        // the early load/extraction, including both saturated-nibble departures.
        for token in 0u16..=255 {
            let lit = (token >> 4) as usize;
            let ml = (token & 15) as usize + 4;
            let mut src = vec![0xee];
            src.extend(0u8..14);
            src.extend([8, 0, token as u8]);
            if lit == 15 {
                src.push(0);
            }
            src.extend((0..lit).map(|i| (i * 73 + 19) as u8));
            src.extend([8, 0]);
            if ml == 19 {
                src.push(0);
            }
            src.push(0x80);
            src.extend(b"lastLIT!");
            let size = 14 + 18 + lit + ml + 8;
            let mut expected = vec![0; size];
            assert_eq!(decode::<15>(&src, &mut expected), Ok(size));
            for cap in [size, size + 64, size - 1] {
                for at_end in [false, true] {
                    let source = crate::guard::Guarded::new(&src, at_end);
                    for arm in [Arm::Words, Arm::Words2] {
                        let mut out = crate::guard::Guarded::new(&vec![0xa5; cap], at_end);
                        let n = invoke(arm, source.bytes(), out.bytes_mut(), 0);
                        if cap >= size {
                            assert_eq!(n, size as i32, "token={token},cap={cap}");
                            assert_eq!(&out.bytes()[..size], expected);
                        } else {
                            assert_eq!(n, -1, "token={token},cap={cap}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_offset_and_length_with_capacity_edges() {
        for off in 1..=64 {
            for len in 4..=80 {
                let src = overlap_block(off, len);
                let mut expected = vec![0; off + len + 8];
                assert_eq!(decode::<15>(&src, &mut expected), Ok(off + len + 8));
                for cap in [off + len + 8, off + len + 72, off + len, off + len - 1] {
                    for arm in [Arm::Words, Arm::Words2] {
                        for fill in [0, 0xff, 0xa5, 0x73] {
                            let mut out = vec![fill; cap + 32];
                            let n = invoke(arm, &src, &mut out[..cap], 0);
                            if cap >= expected.len() {
                                assert_eq!(
                                    n,
                                    expected.len() as i32,
                                    "off={off},len={len},cap={cap}"
                                );
                                assert_eq!(out[..expected.len()], expected);
                            } else {
                                assert_eq!(n, -1, "off={off},len={len},cap={cap}");
                            }
                            assert!(out[cap..].iter().all(|&x| x == fill));
                        }
                    }
                }
            }
        }
    }
}
