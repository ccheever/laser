#[test]
fn seeded_comparisons() {
    let mut state = 0x9823129abe14285fu64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut text = String::new();
    let mut accepted = 0;
    let mut samples = 0;
    let mut formatted = 0;
    let mut out = [0u8; 4096];
    let mut message = String::new();
    for i in 0..1_000_000 {
        samples += 1;
        if i % 37 == 0 {
            text.clear();
            text.push_str(&"µ".repeat(161));
        } else {
            text.clear();
            for _ in 0..next() % 16 {
                text.push(match next() % 5 {
                    0 => '\n',
                    1 => 'µ',
                    2 => 'a',
                    3 => '🦊',
                    _ => char::from_u32((next() % 0x110000) as u32).unwrap_or('\u{fffd}'),
                });
            }
        }
        let mut bytes = text.as_bytes().to_vec();
        if i % 7 == 0 {
            bytes.push(0xff);
        }
        let offset = (next() % (bytes.len() + 1) as u64) as u32;
        let length = match i % 5 {
            0 => 0,
            1 => u32::MAX,
            _ => (next() % 7) as u32,
        };
        let prefix = &bytes[..offset as usize];
        let row = 1 + prefix.iter().filter(|&&x| x == 10).count() as u32;
        let col = 1 + prefix.iter().rev().take_while(|&&x| x != 10).count() as u32;
        let line_number = row + u32::from(i % 13 == 0);
        let line_position = col + u32::from(i % 17 == 0);
        let expected = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|s| {
                position(
                    s,
                    wgpu::SourceLocation {
                        offset,
                        length,
                        line_number,
                        line_position,
                    },
                )
            })
            .map_or(0, |(l, c)| ((l as u64) << 32) | c as u64);
        let actual =
            crate::k::wg_position(&bytes, offset, length, line_number, line_position).unwrap();
        assert_eq!(
            actual, expected,
            "position sample {i} {bytes:?} {offset} {length} {row} {col}"
        );
        accepted += usize::from(expected != 0);
        let at = wgpu::SourceLocation {
            offset,
            length,
            line_number,
            line_position,
        };
        let origin = match next() % 4 {
            0 => None,
            1 => Some(("x'\n", 0)),
            2 => Some(("\u{301}é", 1)),
            _ => Some(("", 2)),
        };
        let (name, prelude) = origin.unwrap_or(("", 0));
        message.clear();
        let parts = [
            "",
            " ",
            "\t",
            "\n",
            "\r\n",
            "\r",
            "= ",
            " = note",
            "\u{2002}",
            "Shader '' parsing ",
            "Shader '' Parsing ",
            "🦊",
            "\0",
            "bad",
        ];
        if i % 4 == 0 {
            message.push_str(parts[9]);
        }
        for _ in 0..next() % 10 {
            message.push_str(parts[next() as usize % parts.len()]);
        }
        if i % 3 == 0 {
            message.push_str(&text);
        }
        let mut wire = message.as_bytes().to_vec();
        if i % 11 == 0 {
            wire.push(0xff);
        }
        let trimmed = message.trim();
        let first = message.len() - message.trim_start().len();
        let span = if trimmed.is_empty() || i % 11 == 0 {
            0
        } else {
            (first as u64) << 32 | (first + trimmed.len()) as u64
        };
        assert_eq!(
            crate::k::wg_error_span(&wire, true).unwrap(),
            span,
            "span {i} {wire:?}"
        );
        let info = wgpu::CompilationInfo {
            messages: vec![wgpu::CompilationMessage {
                message: message.clone(),
                message_type: wgpu::CompilationMessageType::Error,
                location: Some(at),
            }],
        };
        let want = if i % 11 == 0 || i % 7 == 0 {
            None
        } else {
            diagnostic(i, &text, info, &|_| origin)
        };
        let n = crate::k::wg_diagnostic(
            i,
            &bytes,
            &wire,
            name.as_bytes(),
            origin.is_some(),
            prelude as u64,
            actual,
            &mut out,
        )
        .unwrap() as usize;
        assert_eq!(
            out.get(..n),
            Some(want.as_deref().unwrap_or("").as_bytes()),
            "diagnostic {i} {bytes:?} {wire:?} {origin:?} {actual}"
        );
        formatted += usize::from(want.is_some());
        let pitch = (next() % 13) as usize;
        let row = (next() % 12) as usize;
        let n = if pitch > 0 {
            bytes.len() / pitch * row
        } else {
            0
        } + usize::from(i % 13 == 0);
        let valid =
            pitch > 0 && row <= pitch && bytes.len() % pitch == 0 && n == bytes.len() / pitch * row;
        assert_eq!(
            crate::k::wg_unpad(&bytes, &mut out[..n], row as _, pitch as _).unwrap(),
            valid,
            "unpad {i} {bytes:?} {row} {pitch} {n}"
        );
        if valid {
            let want = bytes
                .chunks_exact(pitch)
                .flat_map(|s| s[..row].iter().copied())
                .collect::<Vec<_>>();
            assert_eq!(&out[..n], want, "unpad {i} {bytes:?} {row} {pitch}");
        }
        let n = bytes.len() + usize::from(i % 17 == 0);
        assert_eq!(
            crate::k::wg_copy(&bytes, &mut out[..n]).unwrap(),
            n == bytes.len(),
            "copy {i} {bytes:?} {n}"
        );
        if n == bytes.len() {
            assert_eq!(&out[..n], bytes, "copy {i}");
        }
        let start = next();
        let end = next();
        generated_span(start, i);
        if i % 4 < 2 {
            generated_directory::<4>(end, i)
        } else {
            generated_directory::<32>(end, i)
        }
        crate::window::random_setup(start);
        let mut reason = [0; 512];
        let n = crate::k::wg_surface_reason(4, i, &bytes, &mut reason).unwrap() as usize;
        let expected = if i % 7 == 0 {
            String::new()
        } else {
            let crate::surfaces::CanvasStep::Skip(_, Some(reason)) = crate::surfaces::canvas_step(
                crate::surfaces::CanvasGot::<u8>::Other(text.clone()),
                || unreachable!(),
            ) else {
                panic!()
            };
            reason
        };
        assert_eq!(
            reason.get(..n),
            Some(expected.as_bytes()),
            "acquire error {i} {bytes:?}"
        );
        let bits = match i % 3 {
            0 => next() as u32,
            1 => 0x3f800000,
            _ => 0x3d000000 | (next() as u32 & 0x03ffffff),
        };
        let edges = [0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc12345, 1];
        let bits = edges.get(i as usize).copied().unwrap_or(bits);
        for zero in [false, true] {
            let slope = f32::from_bits(bits);
            let expected = if zero { 0.0 } else { slope };
            let pair = crate::k::wg_bias(start as u32, bits, zero).unwrap();
            assert_eq!(pair as u32, expected.to_bits());
            assert_eq!((pair >> 32) as u32, if zero { 0 } else { start as u32 });
        }
        let want = ticks_to_nanos(start, end, f32::from_bits(bits));
        let got = (crate::k::wg_ticks(start, end, bits, true).unwrap() != 0)
            .then(|| crate::k::wg_ticks(start, end, bits, false).unwrap());
        assert_eq!(want, got, "clock sample {i} {start} {end} {bits}");
        let mut pair = [0; 16];
        pair[..8].copy_from_slice(&start.to_le_bytes());
        pair[8..].copy_from_slice(&end.to_le_bytes());
        let mut ticks = [0];
        let got = crate::k::wg_timestamp(&pair, 0, bits, &mut ticks)
            .unwrap()
            .then_some(ticks[0]);
        assert_eq!(want, got, "timestamp {i} {pair:?} {bits}");
    }
    let mut quoted = 0;
    let mut dst = [0u8; 16];
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        for standalone in [false, true] {
            let input = if standalone {
                c.to_string()
            } else {
                format!("a{c}")
            };
            let want = input.escape_debug().to_string();
            let n = crate::k::wg_quote(input.as_bytes(), standalone, &mut dst).unwrap() as usize;
            assert_eq!(
                &dst[..n],
                want.as_bytes(),
                "scalar {c:?} standalone {standalone}"
            );
            quoted += 1;
        }
    }
    generated_queue(samples as usize);
    println!("RANDOM {samples} {accepted} {quoted} {formatted}");
}

// Additional generated grammar for short command spans. The full GPU
// traces separately check these tag projections against the live driver.
fn generated_span(mut x: u64, i: u32) {
    let mut tags = [0; 24];
    for t in &mut tags {
        *t = match x % 8 {
            0 => 10,
            1 => 23,
            2 => 37,
            3 => 9,
            4 => 32,
            5 => 12,
            _ => (x >> 32) as u8,
        };
        x = x.rotate_left(11) ^ 0x6d14407aa22d6145;
    }
    tags[0] = i as u8;
    let tags = &tags[..(x % 25) as usize];
    let at = if i % 5 == 0 {
        0
    } else {
        (x as usize >> 8) % 26
    };
    let create = |t: u8| matches!(t, 0..=8 | 26 | 28 | 31 | 39 | 40);
    let want = match tags.get(at) {
        None => 6,
        Some(&t) if create(t) => ((at + 1) as u64) << 32,
        Some(t @ (12 | 32)) => {
            let (close, action) = if *t == 12 { (23, 1) } else { (37, 2) };
            tags[at + 1..]
                .iter()
                .position(|&v| v == close)
                .map_or(7, |n| (((at + n + 2) as u64) << 32) | action)
        }
        Some(10) => {
            let n = tags[at + 1..]
                .iter()
                .take_while(|&&v| v == 10 || create(v))
                .count();
            (((at + 1 + n) as u64) << 32) | 4
        }
        Some(&t) => (((at + 1) as u64) << 32) | if t == 9 { 3 } else { 5 },
    };
    assert_eq!(
        crate::k::wg_batch(tags, at as _).unwrap(),
        want,
        "batch {tags:?} {at}"
    );
    let mut jobs=[crate::k::WgPipeline::default();24];
    let n=crate::k::wg_pipelines(tags,&mut jobs).unwrap();
    assert!(jobs[..n as usize].iter().map(|row|row.command as usize)
        .eq(tags.iter().enumerate().filter_map(|(i,&t)|(t==8).then_some(i))), "pipeline jobs {tags:?}");
    let available=(x%10) as u32;
    let workers=crate::k::wg_workers(n,available,false).unwrap();
    if n>1 {
        assert_eq!(workers,available.clamp(2,6).min(n));
        let width=crate::k::wg_chunk(n,workers).unwrap();
        let mut first=0;
        for chunk in jobs[..n as usize].chunks(n.div_ceil(workers) as usize) {
            let end=crate::k::wg_worker_end(n,first,width).unwrap();
            assert_eq!(end-first,chunk.len() as u32,"worker partition {tags:?}");
            first=end;
        }
        assert_eq!(first,n);
    }
    let limit = (x % 12) as u32;
    let mut original=OriginalQueries {capacity:limit, passes:vec![], overflow:vec![]};
    let mut rows=[crate::k::WgPass::default();24];
    let mut counts=[0;2];
    for (j, &tag) in tags.iter().enumerate() {
        if !matches!(tag,12|32) {continue}
        let id=(x as u32).wrapping_add(j as u32);
        let slot=original.alloc(id).unwrap_or(u32::MAX);
        assert!(crate::k::wg_record_pass(&mut rows,&mut counts,id,slot).unwrap());
    }
    assert_eq!(counts[0] as usize,original.passes.len());
    assert!(rows[..counts[1] as usize].iter().map(|row|row.id)
            .eq(original.passes.iter().chain(&original.overflow).copied()),"queries {tags:?} {limit}");
    let enabled = i % 7 != 0;
    let drop_queries = i % 11 == 0;
    let queries = tags
        .iter()
        .filter(|&&v| matches!(v, 12 | 32) && enabled && !drop_queries)
        .count()
        .min(limit as usize);
    assert_eq!(
        crate::k::wg_queries(tags, limit, enabled, drop_queries).unwrap(),
        queries as u32,
        "queries {tags:?} {limit} {enabled} {drop_queries}"
    );
}

// Compare both insertion position and bytes after an edit. Alternate
// shader keys with compact big-endian resource IDs.
fn generated_directory<const N: usize>(mut x: u64, i: u32) {
    let mut keys = Vec::<[u8; N]>::new();
    let mut key = [0; N];
    for _ in 0..(x % 12) {
        for b in &mut key {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            *b = (x >> 56) as u8;
        }
        keys.push(key);
    }
    keys.sort_unstable();
    keys.dedup();
    if i % 2 == 0 {
        key[0] = i as u8;
    }
    let count = keys.len() as u32;
    let slot = keys.partition_point(|k| *k < key);
    let exists = keys.get(slot) == Some(&key);
    let base = (slot as u64) << 32;
    let mut image = keys.as_flattened().to_vec();
    assert_eq!(
        crate::k::wg_find(&image, &key, count).unwrap(),
        base | u64::from(exists),
        "find {keys:?} {key:?}"
    );
    let remove = i % 3 == 0;
    let space = i % 5 != 0;
    if space {
        image.resize(image.len() + N, 0);
    }
    let expected = match (remove, exists, space) {
        (true, true, _) => {
            keys.remove(slot);
            3
        }
        (true, false, _) => 0,
        (false, true, _) => 1,
        (false, false, true) => {
            keys.insert(slot, key);
            2
        }
        _ => 4,
    };
    let got = crate::k::wg_change(&mut image, &key, count, remove).unwrap();
    assert_eq!(
        got,
        base | expected,
        "change {i} {keys:?} {key:?} {remove} {space}"
    );
    assert_eq!(
        &image[..keys.len() * N],
        keys.as_flattened(),
        "changed bytes {i} {key:?} {remove} {space}"
    );
}

// Use the original VecDeque operations as a reference. Repeated IDs have
// distinct payloads so a correct ID cannot mask a stale physical slot.
fn generated_queue(trials: usize) {
    use crate::k;
    let mut expected = std::collections::VecDeque::new();
    let mut state = [0; 11];
    let mut rows = Vec::new();
    let mut slots = Vec::new();
    let mut x = 0x4a30b7a8u32;
    k::wg_open(&mut state, 1, 0).unwrap();
    for payload in 0..trials {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        if x % 17 == 0 {
            expected.make_contiguous().reverse();
            k::wg_reverse(&mut rows, state[8] as _, state[7] as _).unwrap();
        } else if x & 1 == 0 && expected.len() < 64 {
            let id = (x % 13) as u64;
            k::wg_stage(&mut state, true).unwrap();
            if k::wg_start(&mut state, &mut rows, id, false).unwrap() == 3 {
                let n = k::wg_compact(&mut state, &mut rows).unwrap() as usize;
                if n == rows.len() {
                    rows.push(Default::default());
                    slots.push(None);
                }
                assert_eq!(k::wg_start(&mut state, &mut rows, id, false).unwrap(), 1);
            }
            assert!(slots[state[10] as usize].replace(payload).is_none(), "occupied {payload}");
            expected.push_back((id, payload));
            k::wg_stage(&mut state, false).unwrap();
        } else {
            let got = k::wg_next(&mut state, &rows, false).unwrap();
            let item = (got != u32::MAX).then(|| (state[3], slots[state[10] as usize].take().unwrap()));
            assert_eq!(item, expected.pop_front(), "queue trace {payload}");
        }
        assert_eq!(expected.len(), state[7] as usize);
    }
}
