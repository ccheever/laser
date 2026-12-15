#![allow(dead_code, unused_macros)]
include!("fixtures.rs");

fn word(e: Option<Entity>) -> u64 {
    e.map_or(u64::MAX, |v| v.index as u64 | (v.generation as u64) << 32)
}

include!("validation.rs");
include!("trace.rs");
fn main() {
    validation();
    trace(0x5eed);trace(0x0b5e);
    let mut sim = forest(30).unwrap();
    let all = entities(&sim);
    let mut roll = Roll(0x5eed);
    for pass in 0..3 {
        if pass == 1 {
            sim.edit(|w| w.set_parent(all[19], Some(all[20]))).unwrap();
        }
        if pass == 2 {
            sim.edit(|w| w.set_parent_keep_world(all[21], Some(all[0]))).unwrap();
        }
        let w = sim.world();
        for e in all.iter().copied() {
            let list: Vec<_> = w.children(e).collect();
            let mut cursor = w.children(e);
            let take = |i| word(list.get(i).copied());
            let (mut lo, mut hi) = (0, list.len());
            for _ in 0..list.len()+2 {
                let reverse = roll.below(2) != 0;
                let neighbor = if reverse { hi.checked_sub(2).map_or(u64::MAX,take) } else { take(lo+1) };
                let value = if reverse { cursor.next_back() } else { cursor.next() };
                let mut tail = w.children(e).skip(lo).take(hi-lo);
                let front = word(tail.next());
                let back = word(w.children(e).rev().nth(list.len()-hi).filter(|_|hi>lo));
                if value.is_some() {
                    if reverse { hi-=1; } else { lo+=1; }
                }
                let remain: Vec<_> = w.children(e).skip(lo).take(hi-lo).collect();
                println!("{} {front} {back} {neighbor} {} {} {}", reverse as u8,word(value),
                    word(remain.first().copied()),word(remain.last().copied()));
            }
        }
    }
}
