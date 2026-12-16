//! Rust owns allocations. K receives disjoint, call-scoped word slices.
#[allow(dead_code)]
mod k {
    include!(env!("SPACE_BINDINGS"));
}

type Key = [i32; 3];
type Slot = (Key, u32);
const EMPTY: Slot = ([0; 3], u32::MAX);

fn grid([x, y, z]: Key) -> k::GridKey {
    k::GridKey { x, y, z }
}
fn flat((key, place): Slot) -> [u64; 2] {
    let [x, y, z] = key.map(|s| s as u32 as u64);
    [x | (y << 32), z | ((place as u64) << 32)]
}
fn home(key: Key, mask: usize) -> usize {
    let [x, y, z] = key.map(|s| s as u32 as u64);
    let h = x.wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ y.wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        ^ z.wrapping_mul(0x1656_67b1_9e37_79f9);
    ((h ^ (h >> 32)) as usize) & mask
}
fn probe(table: &[Slot], key: Key) -> usize {
    let mask = table.len() - 1;
    let mut at = home(key, mask);
    while table[at] != EMPTY && table[at].0 != key {
        at = (at + 1) & mask;
    }
    at
}
fn erase(table: &mut [Slot], mut at: usize) {
    let mask = table.len() - 1;
    let mut next = (at + 1) & mask;
    while table[next] != EMPTY {
        let start = home(table[next].0, mask);
        if (next.wrapping_sub(start) & mask) >= (next.wrapping_sub(at) & mask) {
            table[at] = table[next];
            at = next;
        }
        next = (next + 1) & mask;
    }
    table[at] = EMPTY;
}
fn clusters() {
    let mut deleted = 0;
    for power in 4..=11 {
        let size = 1usize << power;
        for all_collide in [true, false] {
            let mut table = vec![EMPTY; size];
            let mut slots = vec![flat(EMPTY); size];
            let mut keys = Vec::new();
            for n in 1i32.. {
                let k = [n, -n, n.wrapping_mul(173849)];
                if all_collide && home(k, size - 1) != size - 2 {
                    continue;
                }
                let at = probe(&table, k);
                assert_eq!(
                    at as u32,
                    k::game_space_probe(slots.as_flattened(), grid(k)).unwrap()
                );
                table[at] = (k, n as u32);
                slots[at] = flat(table[at]);
                keys.push(k);
                if keys.len() == size / 2 {
                    break;
                }
            }
            while !keys.is_empty() {
                let key = keys.swap_remove(keys.len() / 3);
                let at = probe(&table, key);
                assert_eq!(
                    at as u32,
                    k::game_space_probe(slots.as_flattened(), grid(key)).unwrap()
                );
                erase(&mut table, at);
                assert!(k::game_space_close(slots.as_flattened_mut(), at as u32).unwrap());
                assert!(table.iter().copied().map(flat).eq(slots.iter().copied()));
                assert_eq!(
                    probe(&table, key) as u32,
                    k::game_space_probe(slots.as_flattened(), grid(key)).unwrap()
                );
                deleted += 1;
            }
        }
    }
    for mut slots in [vec![], vec![5], vec![0; 6], vec![0; 16], vec![1; 15]] {
        let original = slots.clone();
        assert_eq!(k::game_space_probe(&slots, grid([4; 3])).unwrap(), u32::MAX);
        for at in [0, 1, u32::MAX] {
            assert!(!k::game_space_close(&mut slots, at).unwrap());
            assert_eq!(original, slots);
        }
    }
    let mut empty = [flat(EMPTY); 16];
    assert!(!k::game_space_close(empty.as_flattened_mut(), 7).unwrap());
    assert_eq!(empty, [flat(EMPTY); 16]);
    println!(
        "Compared {deleted} full-table states after deletions, including wraparound collisions."
    );
}

fn ranges() {
    let mut count = 0;
    for (lo, hi) in [
        ([-262144; 3], [262144; 3]),
        ([0, -1, 1], [1, 2, 3]),
        ([4; 3], [4; 3]),
        ([-262145; 3], [262145; 3]),
        ([-1; 3], [0; 3]),
        ([0; 3], [65535, 65535, 0]),
    ] {
        let a = lo.map(f64::from);
        let b = hi.map(f64::from);
        let wide = |[x, y, z]: [f64; 3]| k::Wide3 { x, y, z };
        for short in [false, true] {
            let end = hi.map(|x| x - i32::from(short));
            let extent = |i: usize| (i64::from(end[i]) - i64::from(lo[i]) + 1) as u64;
            let n = extent(0) * extent(1) * extent(2);
            for cap in [0, n.saturating_sub(1), n, n + 1, u64::MAX] {
                let r = k::game_space_cells(&wide(a), &wide(b), 1., short, cap).unwrap();
                let ok = (0..3).all(|i| lo[i] >= -262144 && end[i] <= 262144) && n <= cap;
                assert_eq!(r.ok != 0, ok);
                let bounds = k::game_space_endpoints(&wide(a), &wide(b), 1., short).unwrap();
                assert_eq!([bounds.lo.x, bounds.lo.y, bounds.lo.z], lo);
                assert_eq!([bounds.hi.x, bounds.hi.y, bounds.hi.z], end);
                count += 1;
            }
            for key in [
                lo,
                end,
                [0; 3],
                [-1; 3],
                [262145; 3],
                [i32::MAX; 3],
                [i32::MIN; 3],
            ] {
                let inside = (0..3).all(|i| lo[i] <= key[i] && key[i] <= end[i]);
                let val = k::game_space_dense(grid(key), grid(lo), grid(end)).unwrap();
                if inside {
                    let want = (0..3).fold(0, |t, i| t * extent(i) + (key[i] - lo[i]) as u64);
                    assert_eq!(val, want);
                    assert_eq!(
                        val,
                        k::game_space_ordinal(grid(key), grid(lo), grid(end)).unwrap()
                    );
                } else {
                    assert_eq!(val, u64::MAX);
                }
                let mut bits = 0;
                for i in 0..3 {
                    bits |=
                        (u8::from(key[i] > lo[i]) | (u8::from(key[i] < end[i]) << 1)) << (2 * i);
                }
                assert_eq!(
                    bits,
                    k::game_space_sides(grid(key), grid(lo), grid(end)).unwrap()
                );
            }
        }
    }
    for b in [-262145., -1., 0., 1., 262145.] {
        let b: f64 = b;
        for x in [b.next_down(), b, b.next_up()] {
            assert_eq!(
                k::game_space_cell(x, 1.).unwrap(),
                x.floor().clamp(-262145., 262145.) as i32
            );
        }
    }
    println!("Compared {count} admission cases, endpoint rounding, offsets and sides.");
}
fn main() {
    clusters();
    ranges();
    ranges_and_distances();
}

// Compare the legal 32-bit coordinate extremes even though physical cell
// keys are restricted further. Larger radii dispatch to checked Rust.
fn ranges_and_distances() {
    let values = [i32::MIN, -262145, -1, 0, 1, 262145, i32::MAX];
    let pair = |p: k::CellSpan| ([p.lo.x, p.lo.y, p.lo.z], [p.hi.x, p.hi.y, p.hi.z]);
    for &x in &values {
        for &y in &values {
            let key = [x, y, 0];
            for r in [-1i64, 0, 1, 524290, 4294967296] {
                let (a, b) = pair(k::game_space_cube(grid(key), r).unwrap());
                let shifted = |by: i64| {
                    key.map(|v| (i64::from(v) + by).clamp(i32::MIN as i64, i32::MAX as i64) as i32)
                };
                assert_eq!((a, b), (shifted(-r), shifted(r)));
                for &q in &values {
                    let p = [q, x, y];
                    let gap = (0..3)
                        .map(|i| {
                            (i64::from(a[i]) - i64::from(p[i]))
                                .max(i64::from(p[i]) - i64::from(b[i]))
                        })
                        .max()
                        .unwrap()
                        .max(0);
                    assert_eq!(gap, k::game_space_apart(grid(p), grid(a), grid(b)).unwrap());
                    let c = p.map(|v| v.saturating_sub(1));
                    let d = p.map(|v| v.saturating_add(1));
                    let cut = k::game_space_within(grid(a), grid(b), grid(c), grid(d)).unwrap();
                    let lo: [i32; 3] = std::array::from_fn(|i| a[i].max(c[i]));
                    let hi: [i32; 3] = std::array::from_fn(|i| b[i].min(d[i]));
                    assert_eq!(cut.ok != 0, (0..3).all(|i| lo[i] <= hi[i]));
                    assert_eq!(pair(cut), (lo, hi));
                    assert_eq!(
                        k::game_space_inside(grid(p), grid(a), grid(b)).unwrap(),
                        (0..3).all(|i| a[i] <= p[i] && p[i] <= b[i])
                    );
                }
            }
        }
    }
    println!("Compared 1715 range intersections, containment checks and farthest distances.");
}
