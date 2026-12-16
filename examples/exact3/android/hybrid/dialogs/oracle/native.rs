use crate::dialogs::*;
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn roll(v: &mut u32) -> u32 {
    *v ^= *v << 13;
    *v ^= *v >> 17;
    *v ^= *v << 5;
    *v
}
fn text(i: u32, s: &mut u32) -> String {
    match i % 7 {
        0 => String::new(),
        1 => "🌇\0π".into(),
        2 => "a\nb".into(),
        3 => "abc".repeat((roll(s) % 40) as usize),
        _ => roll(s).to_string(),
    }
}
fn sample(i: u32, s: &mut u32) -> Vec<u8> {
    let mut t = DialogTail {
        dialogs: Vec::new(),
        open_stack: Vec::new(),
    };
    for j in 0..roll(s) % 4 {
        let mut r = DialogTailRow {
            node: roll(s),
            generation: roll(s),
            kind: roll(s) as u8,
            commanded: roll(s) % 2 == 0,
            closedby: roll(s) as u8,
            open: roll(s) % 2 == 1,
            title: text(i + j, s),
            message: text(i + 2 + j, s),
            actions: Vec::new(),
        };
        for h in 0..roll(s) % 5 {
            r.actions.push(DialogTailAction {
                node: roll(s),
                generation: roll(s),
                style: roll(s) as u8,
                enabled: roll(s) % 2 == 0,
                title: text(i + h, s),
                test_id: text(i + 3 + h, s),
            });
        }
        t.dialogs.push(r);
    }
    for _ in 0..roll(s) % 6 {
        t.open_stack.push(roll(s));
    }
    let mut b = wire(&t);
    let n = b.len();
    let p = roll(s) as usize % n;
    match i % 16 {
        0 => b.truncate(p),
        1 => b[p] ^= 255,
        2 => b[4..8].fill(255),
        3 => b.extend(roll(s).to_le_bytes()),
        4 => b[0] = 0,
        5 if n >= 24 => b[20..24].fill(255),
        6 => b[n - 4 - 4 * t.open_stack.len()..].fill(255),
        7 if n >= 20 => {
            b[17] = 255;
            b[19] = 128;
        }
        8 => b[p..(p + 3).min(n)].fill(0xc0),
        9 => b.truncate(n - 1),
        10 => {
            b[p] = roll(s) as u8;
            b.push(0);
        }
        _ => {}
    }
    b
}
#[test]
fn ah_generated() {
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    let path = std::env::var("AH_RESULTS").unwrap();
    let mut seed = 0x5b729b3c;
    let mut dst = [0; 160];
    if mode == "bench" {
        let b = loop {
            let b = sample(11, &mut seed);
            if b.len() > 100 {
                break b;
            }
        };
        let mut lines = String::new();
        for _ in 0..9 {
            let t = std::time::Instant::now();
            for _ in 0..100000 {
                black_box(orig_decode_dialog_tail(black_box(&b)).unwrap());
            }
            let rust = t.elapsed().as_nanos();
            let t = std::time::Instant::now();
            for _ in 0..100000 {
                black_box(k::ah_dialogs_decode_dialog_tail(black_box(&b), &mut dst).unwrap());
            }
            lines += &format!("{rust} {} {}\n", t.elapsed().as_nanos(), b.len());
        }
        std::fs::write(path, lines).unwrap();
        return;
    }
    let [refusals, fences, pumps] = check_turns();
    let mut stats = [[0; 2]; 2];
    for i in 0..1_000_000 {
        let b = sample(i, &mut seed);
        for (j, a) in stats.iter_mut().enumerate() {
            let (r, n) = if j == 0 {
                (
                    orig_decode_dialog_tail(&b).map(|t| (t, b.len())),
                    k::ah_dialogs_decode_dialog_tail(&b, &mut dst).unwrap(),
                )
            } else {
                (
                    orig_decode_dialog_tail_prefix(&b),
                    k::ah_dialogs_decode_dialog_tail_prefix(&b, &mut dst).unwrap(),
                )
            };
            let expected = r.map_or_else(Vec::new, |(t, p)| answered(&t, p));
            assert_eq!(
                &dst[..n as usize],
                &expected,
                "iteration {i} mode {j} {b:?}"
            );
            a[(n == 0) as usize] += 1;
        }
    }
    std::fs::write(
        path,
        format!(
            "exact 1000000 {} {}\nprefix 1000000 {} {}\nturn 1000000 {refusals} {fences} {pumps}\n",
            stats[0][0], stats[0][1], stats[1][0], stats[1][1]
        ),
    )
    .unwrap();
}

// Independent event trace for every engine reply combination. The
// verdicts use the provider's enum, including refusals that still pump.
fn check_turns() -> [u32; 3] {
    use exact_engine_api::Verdict;
    let (mut seed, mut counts) = (0x1b701fd5, [0u32; 3]);
    for _ in 0..1_000_000 {
        let v = roll(&mut seed);
        let fenced = v & 4 != 0;
        let post = [
            Verdict::Queued,
            Verdict::QueueFull,
            Verdict::Accepted,
            Verdict::Queued,
        ][v as usize & 3];
        let result = if v & 8 == 0 {
            Verdict::Accepted
        } else {
            Verdict::Dropped
        };
        let mut op = k::ah_dg_post(0, 0, fenced).unwrap();
        assert_eq!(op, 1);
        op = k::ah_dg_post(op, post as u32, fenced).unwrap();
        if post != Verdict::Queued {
            assert_eq!(op, 0);
            counts[0] += 1;
        } else {
            if fenced {
                assert_eq!(op, 2);
                op = k::ah_dg_post(op, 0, fenced).unwrap();
                counts[1] += 1;
            }
            assert_eq!(op, 3);
            op = k::ah_dg_post(op, 0, fenced).unwrap();
            assert_eq!(op, 4);
            op = k::ah_dg_post(op, result as u32, fenced).unwrap();
            assert_eq!(op, if result == Verdict::Accepted { 5 } else { 6 });
            assert_eq!(
                k::ah_dg_post(op, 0, fenced).unwrap(),
                if result == Verdict::Accepted { 7 } else { 0 }
            );
            counts[2] += 1;
        }
        let (now, last) = ((v as u64) << 32, roll(&mut seed) as u64 * 0x100000001);
        assert_eq!(k::ah_dg_tick(last, now).unwrap(), last.max(now));
        let (changed, enabled, pending) = (v & 16 != 0, v & 32 != 0, v & 64 != 0);
        let flags =
            (changed && enabled) as u32 + 2 * (changed || pending) as u32 + 4 * changed as u32;
        assert_eq!(k::ah_dg_finish(changed, enabled, pending).unwrap(), flags);
        assert_eq!(
            k::ah_dg_suppressed(enabled, pending).unwrap(),
            enabled && pending
        );
        let rows = v >> 5;
        let edges = roll(&mut seed);
        let data = roll(&mut seed);
        let words = rows as u64 * 2 + 1 + edges as u64;
        let bytes = 12 + rows as u64 * 64 + data as u64;
        let expected = match (u32::try_from(words), u32::try_from(bytes)) {
            (Ok(_), Ok(_)) => (words << 32) | bytes,
            _ => u64::MAX,
        };
        assert_eq!(k::ah_dg_capacity(rows, edges, data).unwrap(), expected);
    }
    assert!(counts.iter().all(|n| *n > 0));
    counts
}
