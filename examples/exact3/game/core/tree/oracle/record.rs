#![allow(dead_code, unused_macros)]
include!("fixtures.rs");

fn word(e: Option<Entity>) -> u64 {
    e.map_or(u64::MAX, |v| v.index as u64 | (v.generation as u64) << 32)
}

include!("validation.rs");
include!("trace.rs");
include!("between.rs");
include!("registration.rs");
include!("forged.rs");
include!("codec_vectors.rs");
fn main() {
    validation();
    messages();
    between_cases();
    follow::observe();
    reads::every_free_function_of_the_crate_that_takes_a_world_takes_a_key();
    reads::seeded_a_free_function_that_reads_a_world_with_no_key_is_refused();
    trace(0x5eed);
    trace(0x0b5e);
    forged_reads();
    load_charges();
    capacities();
    let mut sim = forest(30).unwrap();
    let all = entities(&sim);
    let mut roll = Roll(0x5eed);
    for pass in 0..3 {
        if pass == 1 {
            sim.edit(|w| w.set_parent(all[19], Some(all[20]))).unwrap();
        }
        if pass == 2 {
            sim.edit(|w| w.set_parent_keep_world(all[21], Some(all[0])))
                .unwrap();
        }
        let w = sim.world();
        for e in all.iter().copied() {
            let list: Vec<_> = w.children(e).collect();
            let mut cursor = w.children(e);
            let take = |i| word(list.get(i).copied());
            let (mut lo, mut hi) = (0, list.len());
            for _ in 0..list.len() + 2 {
                let reverse = roll.below(2) != 0;
                let neighbor = if reverse {
                    hi.checked_sub(2).map_or(u64::MAX, take)
                } else {
                    take(lo + 1)
                };
                let value = if reverse {
                    cursor.next_back()
                } else {
                    cursor.next()
                };
                let mut tail = w.children(e).skip(lo).take(hi - lo);
                let front = word(tail.next());
                let back = word(w.children(e).rev().nth(list.len() - hi).filter(|_| hi > lo));
                if value.is_some() {
                    if reverse {
                        hi -= 1;
                    } else {
                        lo += 1;
                    }
                }
                let remain: Vec<_> = w.children(e).skip(lo).take(hi - lo).collect();
                println!(
                    "{} {front} {back} {neighbor} {} {} {}",
                    reverse as u8,
                    word(value),
                    word(remain.first().copied()),
                    word(remain.last().copied())
                );
            }
        }
    }
    codec_vectors();
}

fn messages() {
    let child = Entity {
        index: 12345,
        generation: 67,
    };
    let parent = Entity {
        index: 89,
        generation: 101112,
    };
    let errors = [
        ParentRefused::Dead(child),
        ParentRefused::ItsOwnParent(child),
        ParentRefused::Cycle { child, parent },
        ParentRefused::Singular { parent },
        ParentRefused::NotFinite { child },
    ];
    let rules = [
        LinkRule::Dead(child),
        LinkRule::NotReciprocal,
        LinkRule::NotAnEnd,
        LinkRule::NotInItsParentsList,
        LinkRule::Cycle,
    ];
    for (i, s) in errors
        .iter()
        .map(ToString::to_string)
        .chain(rules.iter().map(ToString::to_string))
        .enumerate()
    {
        println!(
            "m {} {} {} {s}",
            i + 1,
            word(Some(child)),
            word(Some(parent))
        );
    }
}
