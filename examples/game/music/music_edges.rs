//! Direct checks for states impractical to reach via billions of callbacks.
use game_k::{schedule as k, stream as queue};

fn rust_ramp(a: u32, b: u32, elapsed: u64, total: u64) -> u32 {
    if elapsed >= total {
        return b;
    }
    let Some(num) = (i64::from(b) - i64::from(a)).checked_mul(elapsed as i64) else {
        return u32::MAX;
    };
    let Some(delta) = num.checked_div(total as i64) else {
        return u32::MAX - 1;
    };
    let Some(sum) = i64::from(a).checked_add(delta) else {
        return u32::MAX - 2;
    };
    sum.clamp(0, 65536) as u32
}

fn main() {
    let mut count = 0;
    let edges = [
        0,
        1,
        2,
        3,
        65535,
        65536,
        (1 << 47) - 1,
        1 << 47,
        (1 << 47) + 1,
        (1 << 63) - 1,
        1 << 63,
        (1 << 63) + 1,
        u64::MAX - 1,
        u64::MAX,
    ];
    for a in [0, 1, 32768, 65535, 65536] {
        for b in [0, 1, 32768, 65535, 65536] {
            for elapsed in edges {
                for total in edges {
                    let got = k::game_music_ramp(a, b, elapsed, total).unwrap();
                    assert_eq!(
                        got,
                        rust_ramp(a, b, elapsed, total),
                        "{a} {b} {elapsed} {total}"
                    );
                    count += 1;
                }
            }
        }
    }
    let mut commits = 0;
    for cap in 1..=94 {
        let mut tags = vec![0u64; cap];
        for head in 0..cap {
            for used in 0..=cap {
                let mut q = queue::game_music_new().unwrap();
                q.head = head as u32;
                q.used = used as u32;
                assert_eq!(
                    queue::game_music_tail(&q, 0, cap as u32, false).unwrap(),
                    94
                );
                let tail = queue::game_music_tail(&q, q.generation, cap as u32, false).unwrap();
                let r = queue::game_music_commit(&q, &mut tags, tail, 91, 1024).unwrap();
                if used == cap {
                    assert_eq!(tail, 95);
                    assert_eq!(r.error, 1);
                } else {
                    assert_eq!(tail as usize, (head + used) % cap);
                    assert_eq!(r.used, q.used + 1);
                    assert_eq!(r.error, 0);
                    assert_eq!(tags[tail as usize], (1024u64 << 32) | 91);
                    assert!(r.head < cap as u32 && r.used <= cap as u32);
                }
                commits += 1;
            }
        }
    }
    println!("Matched {count} signed fade cases. Checked {commits} ring states through 94 slots.");
}
