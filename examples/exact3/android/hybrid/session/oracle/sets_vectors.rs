use std::collections::BTreeSet;

fn main() {
    let mut sets = [BTreeSet::new(), BTreeSet::new()];
    for (side, op, id) in [
        (0, 1, 9u32),
        (0, 1, 1),
        (0, 1, 5),
        (0, 1, 5),
        (1, 1, 5),
        (1, 1, 0),
        (1, 1, 9),
        (0, 1, u32::MAX),
        (0, 2, 1),
        (0, 2, 1),
        (1, 2, 9),
        (1, 1, 7),
        (1, 1, u32::MAX),
        (0, 2, 9),
        (0, 2, u32::MAX),
        (1, 0, 0),
        (0, 0, 0),
        (1, 1, 0),
        (0, 1, 0),
    ] {
        let changed = match op {
            0 => {
                sets[side].clear();
                false
            }
            1 => sets[side].insert(id),
            _ => sets[side].remove(&id),
        };
        print!(
            "{side} {op} {id} {} {} {}",
            changed as u8,
            sets[side].contains(&id) as u8,
            sets[side].is_empty() as u8
        );
        for keys in [
            sets[0].union(&sets[1]).collect::<Vec<_>>(),
            sets[0].symmetric_difference(&sets[1]).collect(),
        ] {
            print!(" {}", keys.len());
            for x in keys {
                print!(" {x}");
            }
        }
        println!();
    }
}
