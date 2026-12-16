use crate::delta::{orig_push_str, orig_rgba_to_argb};
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn roll(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}
#[test]
fn ah_generated() {
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    let path = std::env::var("AH_RESULTS").unwrap();
    let mut expected = Vec::with_capacity(256);
    let mut dst = [0u8; 256];
    if mode == "bench" {
        let s = "text field 🂡\nPress Enter to continue";
        let mut samples = String::new();
        for _ in 0..9 {
            let start = std::time::Instant::now();
            for _ in 0..200000 {
                expected.clear();
                orig_push_str(black_box(&mut expected), black_box(s));
                black_box(&expected);
            }
            let rust = start.elapsed().as_nanos();
            let start = std::time::Instant::now();
            for _ in 0..200000 {
                black_box(
                    k::ah_delta_string(black_box(s.as_bytes()), black_box(&mut dst)).unwrap(),
                );
            }
            samples += &format!("{rust} {} {}\n", start.elapsed().as_nanos(), s.len());
        }
        std::fs::write(path, samples).unwrap();
        return;
    }
    let mut seed = 0x5ebd1341;
    let mut text = String::new();
    let mut counts = [0usize; 3];
    for i in 0..1_000_000 {
        let color = roll(&mut seed);
        assert_eq!(
            orig_rgba_to_argb(color),
            k::ah_delta_rgba_to_argb(color).unwrap(),
            "{i} rgba {color}"
        );
        text.clear();
        for _ in 0..roll(&mut seed) % 37 {
            let scalar = roll(&mut seed);
            text.push(match scalar % 8 {
                0 => '\0',
                1 => '\n',
                2 => '\r',
                3 => '\u{10ffff}',
                4 => '\u{0301}',
                5 => (scalar as u8) as char,
                _ => char::from_u32(scalar % 0x110000).unwrap_or('λ'),
            });
        }
        expected.clear();
        orig_push_str(&mut expected, &text);
        let n = k::ah_delta_string(text.as_bytes(), &mut dst).unwrap();
        assert_eq!(expected, &dst[..n as usize], "{i} {text:?}");
        counts[0] += 1;
        counts[1] += text.is_empty() as usize;
        counts[2] += text.contains('\0') as usize;
    }
    std::fs::write(
        path,
        format!(
            "string {} {} {}\nrgba {}\n{}{}",
            counts[0],
            counts[1],
            counts[2],
            counts[0],
            retained(&mut seed),
            gestures(&mut seed)
        ),
    )
    .unwrap();
}

fn retained(seed: &mut u32) -> String {
    use std::collections::BTreeSet;
    use std::collections::HashMap;
    let mut keys = BTreeSet::new();
    let mut scan = [0; 45];
    let mut right = [0; 25];
    let mut matches = 0u64;
    let mut sent = HashMap::<u32, Vec<u32>>::new();
    let mut dir = vec![0];
    let mut data = vec![];
    let (mut notifications, mut changed, mut erased, mut clears, mut retries) =
        (0u64, 0u32, 0u32, 0u32, 0u32);
    let mut order = [0; 12];
    let mut ids = [0; 12];
    let mut incoming = [0; 60];
    let mut expected = Vec::new();
    for i in 0..1_000_000 {
        let r = roll(seed);
        let id = if i % 23 == 0 { u32::MAX } else { (r >> 8) & 31 };
        let count = (r % 13) as usize;
        let old = sent.get(&id).map(Vec::as_slice).unwrap_or_default();
        let loc = k::ah_index_get(&dir, data.len() as u32, id).unwrap();
        assert_eq!(loc != u64::MAX, sent.contains_key(&id));
        let previous = if loc == u64::MAX {
            &[][..]
        } else {
            let at = (loc >> 32) as usize;
            &data[at..at + loc as u32 as usize]
        };
        assert_eq!(old, previous);
        expected.clear();
        let mut children = Vec::with_capacity(count);
        for row in incoming[..5 * count].chunks_exact_mut(5) {
            let q = roll(seed);
            let child = q & 31;
            let live = (q >> 5) & 3 != 0;
            let current = q >> 8;
            let saved = (q & 128 != 0).then_some(current ^ ((q >> 13) & 1));
            row.copy_from_slice(&[
                child,
                live as u32,
                current,
                saved.is_some() as u32,
                saved.unwrap_or(0),
            ]);
            if !old.contains(&child) && live && saved == Some(current) {
                expected.push(child);
            }
            children.push(child);
        }
        let stream: BTreeSet<u32> = children.iter().copied().collect();
        right[0] = stream.len() as u32;
        for (i, &key) in stream.iter().enumerate() {
            right[1 + 2 * i] = key;
        }
        let exclusive = r & 32 != 0;
        let size = k::ah_delta_set_scan(&dir, &right, exclusive, &mut scan).unwrap() as usize;
        if exclusive {
            assert!(keys.symmetric_difference(&stream).eq(scan[..size].iter()));
        } else {
            assert!(keys.union(&stream).eq(scan[..size].iter()));
        }
        matches += size as u64;
        let n = k::ah_delta_moves(previous, &incoming[..5 * count], &mut order, &mut ids).unwrap();
        assert_eq!(&ids[..n as usize], expected, "change {i}");
        notifications += n as u64;
        if r % 503 == 0 {
            clears += 1;
            sent.clear();
            keys.clear();
            assert!(k::ah_index_reset(&mut dir).unwrap());
        } else if r & 7 == 0 {
            keys.remove(&id);
            erased += sent.remove(&id).is_some() as u32;
            assert_eq!(
                k::ah_index_set(&mut dir, &mut data, id, &[], true).unwrap(),
                0
            );
        } else {
            if r % 5 == 1 {
                children = old.to_vec();
            }
            let differs = sent.get(&id) != Some(&children);
            loop {
                let v = k::ah_retained_update(&mut dir, &mut data, id, &children).unwrap();
                if v <= 1 {
                    assert_eq!(v, differs as u64);
                    break;
                }
                assert_ne!(v, u64::MAX);
                dir.resize(dir.len().max((v >> 32) as usize), 0);
                data.resize(data.len().max(v as u32 as usize), 0);
                retries += 1;
            }
            changed += differs as u32;
            keys.insert(id);
            sent.insert(id, children);
        }
        assert_eq!(k::ah_index_count(&dir).unwrap() as usize, sent.len());
    }
    format!("retained 1000000 {notifications} {changed} {erased} {clears} {retries} {matches}\n")
}

// An independent set model for generated streams. The actual calls
// to the original encoder are captured separately by record_gestures.
fn gestures(seed: &mut u32) -> String {
    use std::collections::BTreeSet;
    let mut keys = [0; 12];
    let mut order = [0; 12];
    let mut marks = [0; 12];
    let mut rows = [0; 60];
    let (mut publishes, mut removes, mut empty, mut wholes) = (0u64, 0u64, 0u64, 0u64);
    for i in 0..1_000_000 {
        let q = roll(seed);
        let whole = q & 3 == 0;
        wholes += whole as u64;
        let count = (q % 13) as usize;
        let mut current = [None; 8];
        for value in &mut current {
            let r = roll(seed);
            *value = if r % 4 == 0 { None } else { Some((r >> 3) % 4) };
        }
        let mut seen = BTreeSet::new();
        let mut expected = [0u32; 12];
        for j in 0..count {
            let r = roll(seed);
            let id = (r & 7) as usize;
            let source = (j / 4) as u32;
            let mask = if r & 16 == 0 { 255 } else { r >> 24 };
            let text = current[id];
            rows[j * 5..j * 5 + 5].copy_from_slice(&[
                id as u32,
                source,
                mask,
                text.is_some() as u32,
                text.unwrap_or_default(),
            ]);
            match (whole, source) {
                (true, 1) => expected[j] = (text.unwrap_or_default() != 0) as u32,
                (false, 0) if seen.insert(id) => expected[j] = text.is_some() as u32,
                (false, 1) if mask == 255 && seen.insert(id) => {
                    expected[j] = (text.unwrap_or_default() != 0) as u32
                }
                (false, 2) if text.is_none() => expected[j] = 2,
                _ => {}
            }
            publishes += (expected[j] == 1) as u64;
            removes += (expected[j] == 2) as u64;
            empty += (expected[j] == 1 && text == Some(0)) as u64;
        }
        marks.fill(u32::MAX);
        assert!(k::ah_delta_gesture_plan(
            whole,
            &rows[..count * 5],
            &mut keys,
            &mut order,
            &mut marks
        )
        .unwrap());
        assert_eq!(&expected[..count], &marks[..count], "gesture {i}");
        assert!(marks[count..].iter().all(|&v| v == u32::MAX));
    }
    format!("gestures 1000000 {wholes} {publishes} {removes} {empty}\n")
}
