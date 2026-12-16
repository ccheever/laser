// Independent checks against the original greedy split and i128 geometry.
use laser_columns as k;
use std::cmp::{max, min};

struct Samples(u64);
impl Samples {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    fn raw(&mut self) -> i32 {
        match self.next() % 8 {
            0 => i32::MIN,
            1 => i32::MAX,
            2 => -1,
            3 => 0,
            4 => 64,
            _ => self.next() as i32,
        }
    }
}

fn greedy(runs: &[i32], count: usize) -> i32 {
    let mut parts = vec![1i64; runs.len()];
    let column = |i: usize, pieces: i64| (i64::from(runs[i]) + pieces - 1) / pieces;
    for _ in runs.len()..count {
        let i = (0..runs.len())
            .max_by_key(|&i| column(i, parts[i]))
            .unwrap();
        parts[i] += 1;
    }
    (0..runs.len()).map(|i| column(i, parts[i])).max().unwrap() as i32
}

#[test]
fn zero_runs_ties_and_every_small_split() {
    for len in 1..=5 {
        for mut bits in 0usize..4usize.pow(len) {
            let data: Vec<_> = (0..len)
                .map(|_| {
                    let n = [0, 1, 5, 9][bits % 4];
                    bits /= 4;
                    n
                })
                .collect();
            for count in 1..=12 {
                assert_eq!(
                    k::column_share(&data, count as u64),
                    Ok(greedy(&data, count)),
                    "{data:?}, {count}"
                );
            }
        }
    }
}

#[test]
fn seed_and_probe_sequence_matches_each_credit() {
    let mut r = Samples(82);
    for case in 0..5000 {
        let count = (1 + r.next() % 32) as usize;
        let len = (1 + r.next() % 19) as usize;
        let start = r.raw();
        let end = r.raw();
        let maximum = if case % 3 != 0 {
            i32::MAX
        } else {
            r.raw().max(64)
        };
        let mut s = k::column_begin(start, end, maximum, count as u32).unwrap();
        let mut runs = vec![];
        let mut packed = vec![];
        for i in 0..len {
            let a = r.raw();
            let b = r.raw();
            let x = k::column_run(&mut s, a, b, i + 1 != len).unwrap();
            let length = b.saturating_sub(a).max(0);
            assert_eq!(x.height, length);
            runs.push(length);
            if x.save {
                packed.push(length);
            }
        }
        assert_eq!(s.stage, 1);
        let mut low = greedy(&runs, count);
        let tallest = r.raw().max(0);
        let (margin, height) = (r.raw().max(0), r.raw());
        let leading = r.next() % 2 == 0;
        low = low.max(tallest).max(64);
        if leading && margin >= low {
            low = if height == 0 {
                margin
            } else {
                let first = max(low, height);
                if first > margin {
                    first
                } else {
                    let trials = i64::from(margin - first) / i64::from(height) + 1;
                    first.saturating_add(
                        (trials * i64::from(height)).clamp(i32::MIN as i64, i32::MAX as i64) as i32,
                    )
                }
            };
        }
        let mut stage = if low >= maximum { 3 } else { 2 };
        low = low.min(maximum);
        assert_eq!(
            k::column_seed(&mut s, &packed, tallest, margin, height, leading),
            Ok(stage)
        );
        assert_eq!(s.low, low);
        packed.fill(i32::MIN);
        std::hint::black_box(&packed);
        drop(packed);
        let (mut column, mut passes, mut least, mut violated) = (0usize, 0u32, None::<i32>, false);
        for _ in 0..(64 * max(count, len) + 1) {
            if stage != 2 {
                break;
            }
            let more = r.next() % 8 != 0;
            let violates = r.next() % 4 == 0;
            let shortage = (r.next() % 3 != 0).then(|| (r.next() % 128) as i32);
            if let Some(d) = shortage {
                least = Some(least.unwrap_or(d).min(d));
            }
            violated |= violates && more;
            column += 1;
            if !more || column >= max(count, len) {
                if !more && !violated {
                    stage = 3;
                } else if let Some(d) = least.filter(|&d| low.saturating_add(d) < maximum) {
                    passes += 1;
                    if passes >= 64 {
                        stage = 4;
                    } else {
                        low = low.saturating_add(d);
                        column = 0;
                        least = None;
                        violated = false;
                    }
                } else {
                    low = maximum.min(end.saturating_sub(start).max(low));
                    stage = 3;
                }
            }
            assert_eq!(
                k::column_probe(
                    &mut s,
                    more,
                    violates,
                    shortage.is_some(),
                    shortage.unwrap_or(0)
                ),
                Ok(stage)
            );
            assert_eq!(s.restart, stage == 2 && column == 0);
            assert_eq!(
                (s.low, s.column as usize, s.passes, s.has_least, s.violated),
                (low, column, passes, least.is_some(), violated)
            );
        }
        assert_ne!(stage, 2);
        let closed = s;
        assert_eq!(k::column_probe(&mut s, true, true, true, 1), Ok(stage));
        assert_eq!(closed, s);
    }
}

#[test]
fn pass_limit_and_skipped_leading_boxes() {
    let mut s = k::ColumnBalance {
        maximum: 10000,
        count: 1,
        ..Default::default()
    };
    k::column_run(&mut s, 0, 1, false).unwrap();
    assert_eq!(k::column_seed(&mut s, &[], 0, 100, 13, true), Ok(2));
    assert_eq!(s.low, 103);
    for n in 1..64 {
        assert_eq!(k::column_probe(&mut s, true, true, true, 1), Ok(2));
        assert_eq!((s.column, s.passes, s.low), (0, n, 103 + n as i32));
    }
    assert_eq!(k::column_probe(&mut s, true, true, true, 1), Ok(4));
    assert_eq!(s.passes, 64);
}

#[test]
fn track_geometry_agrees_with_the_wide_reference() {
    let mut r = Samples(191);
    for _ in 0..50_000 {
        let (inline, width, gap) = (r.raw(), r.raw(), r.raw().max(0));
        let has_width = r.next() % 2 == 0;
        let authored = r.next() as u16 as u32;
        let expected = if has_width {
            if width < 0 {
                0
            } else {
                let fit = ((inline as i64 + gap as i64) / (width.max(64) as i64 + gap as i64))
                    .max(1) as u32;
                if authored == 0 {
                    fit
                } else {
                    min(authored, fit)
                }
            }
        } else {
            authored
        };
        assert_eq!(
            k::column_count(inline, gap, width, has_width, authored),
            Ok(expected)
        );
        if expected == 0 {
            continue;
        }
        let (inside, all) = (r.raw().max(0), r.raw().max(0));
        let data = k::column_tracks(inline, inside, all, expected).unwrap();
        let remaining = (inline as i64 - inside as i64).max(0);
        assert_eq!(data.width, (remaining / expected as i64) as i32);
        let advance = i128::from(remaining) + i128::from(all);
        for index in [0, 1, expected, r.next(), u32::MAX] {
            let n = i128::from(expected);
            let offset = ((advance * i128::from(index) + n / 2) / n).min(i32::MAX as i128) as i32;
            assert_eq!(k::column_offset(data, index), Ok(offset));
            let rtl = r.next() % 2 == 1;
            let (x, y, row) = (r.raw(), r.raw(), r.raw());
            let pos = k::column_position(data, index, rtl, inline, x, y, row).unwrap();
            let left = if rtl {
                inline.saturating_sub(data.width).saturating_sub(offset)
            } else {
                offset
            };
            assert_eq!(
                (pos.x, pos.y),
                (x.saturating_add(left), y.saturating_add(row))
            );
        }
    }
}

#[test]
fn row_and_intrinsic_bounds() {
    let mut r = Samples(416);
    for case in 0..20000 {
        let (a, b, edges, width, gaps) = (r.raw(), r.raw(), r.raw(), r.raw(), r.raw().max(0));
        let has_width = case & 1 != 0;
        let count = 1 + r.next() % 65535;
        let (lo, hi) = (
            a.saturating_sub(edges).max(0),
            b.saturating_sub(edges).max(0),
        );
        let total = |w: i32| {
            (i64::from(w) * i64::from(count) + i64::from(gaps)).min(i32::MAX as i64) as i32
        };
        let x = if has_width { lo.min(width) } else { total(lo) };
        let y = total(hi.max(if has_width { width } else { 0 })).max(x);
        let reply = k::column_intrinsic(a, b, edges, width, gaps, has_width, count).unwrap();
        assert_eq!((reply.minimum, reply.maximum), (x, y));
        let (definite, seq, aligned) = (case & 2 != 0, case & 4 != 0, case & 8 != 0);
        let (row, outer, inner) = (r.raw(), r.raw(), r.raw());
        let natural = b.saturating_sub(a).max(0);
        let cap = outer.saturating_sub(edges).saturating_sub(row);
        let available = if definite {
            inner.saturating_sub(row)
        } else {
            cap
        };
        let expected = if seq {
            if definite {
                available.max(64)
            } else if natural < 64 {
                natural
            } else {
                natural.min(cap).max(64)
            }
        } else if natural == 0 {
            0
        } else {
            available.max(64)
        };
        let plan = k::column_row(a, b, outer, edges, row, inner, definite, seq, aligned).unwrap();
        assert_eq!(
            (plan.height, plan.balance, plan.track_extent),
            (
                expected,
                !seq && natural != 0,
                seq && (!definite || aligned)
            )
        );
    }
}

#[test]
fn sharp_splits_and_packing_thresholds() {
    let m = i32::MAX;
    assert_eq!(k::column_share(&[], 1), Ok(0));
    for (a, b) in [
        (m, m),
        (m, m - 1),
        (m, 0),
        (m, 1),
        (1, m),
        (m / 3, m - 2),
        (0, 0),
    ] {
        for runs in [
            vec![a, b],
            vec![0, a, b, 0],
            vec![0, a, b, 0, m - 2],
            vec![0, a, 0, 0, 0],
        ] {
            for count in 1..=35 {
                let peak = greedy(&runs, count);
                assert_eq!(k::column_share(&runs, count as u64), Ok(peak));
                let mut s = k::column_begin(0, 1, m, count as u32).unwrap();
                let mut packed = vec![];
                for (i, &n) in runs.iter().enumerate() {
                    let part = k::column_run(&mut s, 0, n, i + 1 < runs.len()).unwrap();
                    if part.save {
                        packed.push(part.height);
                    }
                }
                assert_eq!(packed.len(), runs.len().min(count - 1));
                assert_eq!(
                    k::column_seed(&mut s, &packed, 0, 0, 0, false),
                    Ok(if peak == m { 3 } else { 2 })
                );
                assert_eq!(s.low, peak.max(64));
            }
        }
    }
    for count in [u32::MAX as u64, u32::MAX as u64 + 1, u64::MAX] {
        assert_eq!(k::column_share(&[m, m], count), Ok(1));
    }
}
#[test]
fn large_balanced_runs_fit_with_one_extra_column() {
    // 65,534 nonzero runs require at least this height. Even the
    // smallest runs would require a second column at the previous height.
    let mut s = k::column_begin(0, 1, i32::MAX, 65535).unwrap();
    let mut lengths = Vec::new();
    for i in 0..65534 {
        let run = k::column_run(&mut s, 0, i32::MAX - 1, i != 65533).unwrap();
        assert!(run.save);
        lengths.push(run.height);
    }
    assert_eq!(k::column_seed(&mut s, &lengths, 0, 0, 0, false), Ok(2));
    assert_eq!(s.low, i32::MAX - 1);
}
#[test]
fn reject_invalid_stages_and_lengths() {
    let mut s = k::column_begin(0, 400, 400, 0).unwrap();
    assert_eq!(s.stage, 5);
    s.stage = 2;
    assert_eq!(k::column_probe(&mut s, false, false, false, 0), Ok(5));
    let mut t = k::column_begin(0, 400, 400, 3).unwrap();
    assert_eq!(k::column_seed(&mut t, &[], 0, 0, 0, false), Ok(5));
    assert_eq!(k::column_probe(&mut t, true, true, true, 1), Ok(5));
    let mut t = k::column_begin(0, 400, 400, 3).unwrap();
    k::column_run(&mut t, 0, 20, true).unwrap();
    k::column_run(&mut t, 20, 220, false).unwrap();
    for runs in [
        &[][..],
        &[20],
        &[20, 199],
        &[20, 201],
        &[-1, 200],
        &[20, 200, 0],
    ] {
        let mut forged = t;
        assert_eq!(k::column_seed(&mut forged, runs, 0, 0, 0, false), Ok(5));
        assert_eq!(forged.stage, 5);
    }
    let mut packed = vec![20, 200];
    assert_eq!(k::column_seed(&mut t, &packed, 0, 0, 0, false), Ok(2));
    packed.fill(i32::MIN);
    std::hint::black_box(&packed);
    drop(packed);
    for n in 1..5 {
        for i in 0..3 {
            assert_eq!(k::column_probe(&mut t, true, true, true, 1), Ok(2));
            assert_eq!(t.restart, i == 2);
        }
        assert_eq!(t.low, 100 + n);
    }
    assert_eq!(k::column_probe(&mut t, false, false, false, 0), Ok(3));
    let before = t;
    assert_eq!(k::column_probe(&mut t, true, false, false, 0), Ok(3));
    assert_eq!(t, before);
}
#[test]
fn used_and_shift_preserve_saturation_order() {
    let mut r = Samples(19);
    for i in 0..20000 {
        let (available, extent, space, edges) = (r.raw(), r.raw(), r.raw(), r.raw());
        let (tracked, definite, aligned) = (i & 1 != 0, i & 2 != 0, i & 4 != 0);
        let column = if i & 8 == 0 { 0 } else { r.next() };
        let used = tracked
            .then_some(extent)
            .filter(|_| {
                if definite {
                    column == 0
                } else {
                    column > 0 || aligned
                }
            })
            .map_or(available, |height| height.min(available));
        assert_eq!(
            k::column_used(available, extent, tracked, definite, aligned, column),
            Ok(used)
        );
        for divisor in [0, 1, 2] {
            let shift = if divisor == 0 {
                0
            } else {
                space.saturating_sub(edges).saturating_sub(used).max(0) / divisor
            };
            assert_eq!(k::column_shift(space, edges, used, divisor), Ok(shift));
        }
    }
}
