use exact_core_plan::lists::{repair_for, EXTENT, VIEW};
include!("abi/lists.rs");
fn main() {
    let input = std::fs::read_to_string("keys").unwrap();
    let (support, rest) = input.split_once("\n\n").unwrap();
    let table = support.lines().collect::<Vec<_>>();
    let keys = rest.lines().collect::<Vec<_>>();
    let messages = keys
        .iter()
        .map(|key| repair_for(key).unwrap())
        .collect::<Vec<_>>();
    let mut seed = 7749u64;
    let mut hits = [0; 2];
    let mut compared = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let list = if i % 2 == 0 { &table } else { &keys };
        let mut name = list[(seed >> 32) as usize % list.len()].as_bytes().to_vec();
        let j = (seed >> 16) as usize % name.len();
        match seed % 5 {
            0 => name[j] = (seed >> 24) as u8,
            1 => name.truncate(j),
            2 => name.push(seed as u8),
            3 => {
                name.remove(j);
            }
            _ => {}
        }
        let text = std::str::from_utf8(&name).unwrap_or("");
        let fix = cp_lists_repair_for(&name).unwrap();
        let item = cp_lists_lookup(&name).unwrap();
        assert_eq!(
            fix.checked_sub(1).map(|k| messages[k as usize]),
            repair_for(text),
            "{i} {name:?}"
        );
        assert_eq!(
            item.checked_sub(1).map(|k| table[k as usize]),
            table.iter().find(|&&k| k == text).copied(),
            "{i} {name:?}"
        );
        compared += 1;
        hits[0] += usize::from(fix != 0);
        hits[1] += usize::from(item != 0);
    }
    assert!(hits.iter().all(|&n| n > 0));
    println!("{compared} {} {}", hits[0], hits[1]);
    println!("{VIEW}\t{EXTENT}");
    for key in table {
        println!("lookup\t{key}");
    }
    for (key, fix) in keys.into_iter().zip(messages) {
        println!("repair\t{key}\t{fix}");
    }
}
