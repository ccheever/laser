// Differential stress for the bytecode entry points exercised by the region cases.
#[allow(dead_code, unused_imports)]
mod k {
    include!("out/ce.rs");
}
use exact_plan::bytes::Reader;

fn main() {
    const SEED: u64 = 0x268b_9434_89aa_e943;
    let mut random = SEED;
    let mut next = || {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random.to_le_bytes()
    };
    let mut counts = [0u64; 7];
    let mut tags = [false; 256];
    let mut wire = Vec::new();
    let mut steps = vec![0; 1024];
    let mut output = vec![0; 512 * 160 + 128];
    for i in 0u32..1_000_000 {
        wire.clear();
        let tag = i.to_le_bytes()[0];
        let bytes = next();
        match i % 16 {
            0..=4 if i >= 4096 => {
                // Forward, backward, end, nested and misaligned targets.
                wire.extend([4, [29, 30, 31, 48, 49][usize::from(bytes[0] % 5)]]);
                wire.extend(
                    [0u32, 1, 2, 6, 7, 11, 12, 13, u32::MAX][usize::from(bytes[1] % 9)]
                        .to_le_bytes(),
                );
                wire.extend([29, 11, 0, 0, 0, 40]);
                if i % 16 == 2 {
                    wire.push(255);
                }
            }
            5..=7 if i >= 4096 => {
                wire.push(41);
                for n in [bytes[0], bytes[1]] {
                    wire.extend(
                        [0u32, 0xff_ffff, 0x100_0000, u32::MAX][usize::from(n % 4)].to_le_bytes(),
                    );
                }
                wire.extend(&bytes[2..4]);
                if i % 16 == 7 {
                    wire.pop();
                }
            }
            8 if i >= 4096 => wire.extend([33, bytes[0], 40]),
            9 if i >= 4096 => {
                for _ in 0..bytes[1] % 10 {
                    wire.push(0);
                    wire.extend(next());
                    wire.push(5);
                }
                wire.extend([35, 255, 255, 255, 255, bytes[2], bytes[3], 40]);
            }
            10 if i >= 4096 => {
                wire.resize(usize::from(bytes[0] % 16), 4);
                wire.push(bytes[1]);
                wire.extend(&bytes[2..2 + usize::from(bytes[2] % 6)]);
            }
            _ => {
                wire.push(tag);
                wire.extend(bytes);
                wire.extend(next());
                wire.truncate(1 + usize::try_from((i / 256) % 12).unwrap());
            }
        }
        if i == 0 {
            wire.clear();
        }
        if (1..=3).contains(&i) {
            wire.clear();
            wire.resize([0, 512, 256, 257][usize::try_from(i).unwrap()], 4);
        }
        if let Some(&head) = wire.first() {
            tags[usize::from(head)] = true;
        }
        let mut args = [0u64; 4];
        let mut reader = Reader::new(&wire);
        let decoded = k::ce_instruction(&wire, 0, &mut args).unwrap();
        match exact_core_eval::instruction(&mut reader) {
            Ok((op, values)) => {
                assert_eq!(
                    u64::from(decoded),
                    u64::try_from(reader.position()).unwrap(),
                    "{i} {wire:?}"
                );
                assert_eq!(
                    args,
                    [op as u64, values[0], values[1], values[2]],
                    "{i} {wire:?}"
                );
            }
            Err(_) => assert_eq!(decoded, u32::MAX, "{i} {wire:?}"),
        }
        let result = k::ce_lower(&wire, &mut steps).unwrap();
        if i == 2 || i == 3 {
            let answer = exact_core_eval::lower(&wire).unwrap();
            assert!(
                answer
                    .iter()
                    .enumerate()
                    .all(|(j, s)| s.pc == j && s.operand == 0)
            );
            let packed = k::ce_lower(&wire, &mut steps[..512]).unwrap();
            assert_eq!(
                packed,
                if i == 2 {
                    256
                } else {
                    (0xffff_fffd_u64 << 32) | 256
                }
            );
        }
        let class = usize::try_from(result >> 32).unwrap();
        assert!(class < counts.len(), "{i} {wire:?} {result}");
        counts[class] += 1;
        let rust = exact_core_eval::lower(&wire);
        match &rust {
            Ok(rows) => {
                assert_eq!(result, u64::try_from(rows.len()).unwrap(), "{i} {wire:?}");
                for (j, step) in rows.iter().enumerate() {
                    assert_eq!(
                        (steps[j * 2] >> 32, steps[j * 2 + 1]),
                        (u64::try_from(step.pc).unwrap(), step.operand),
                        "{i} {wire:?}"
                    );
                }
            }
            Err(_) => assert_ne!(class, 0, "{i} {wire:?}"),
        }
        let rendered = k::ce_linked_body(&wire, &mut steps, &mut output).unwrap();
        let original = exact_core_eval::linked_body(&wire);
        assert_eq!(rendered >> 32, u64::from(original.is_err()), "{i} {wire:?}");
        let length = usize::try_from(rendered & u64::from(u32::MAX)).unwrap();
        let text = std::str::from_utf8(&output[..length]).unwrap();
        if let Err(e) = rust {
            assert_eq!(text, e, "{i} {wire:?}");
        }
        assert_eq!(text, original.unwrap_or_else(|e| e), "{i} {wire:?}");
    }
    assert!(counts.iter().all(|&n| n > 0) && tags.iter().all(|&v| v));
    println!(
        "{SEED} {} {} {counts:?}",
        counts.iter().sum::<u64>(),
        tags.iter().filter(|&&v| v).count()
    );
}
