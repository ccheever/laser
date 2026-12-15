// Oracle only. Partition scalar values by their identical effect on all
// reachable non-CJK width states. Refine the partition in scalar order,
// so the output is independent of the map's seed and platform.
#![allow(dead_code, unexpected_cfgs)]
#[path = "width/lookup.rs"]
mod lookup;
#[path = "width/props.rs"]
mod props;
#[path = "width/gen/tables.rs"]
mod tables;
#[path = "width/width_info.rs"]
mod width_info;
use std::collections::HashMap;
use width_info::WidthInfo;
fn literal(name: &str, data: &[u8]) {
    print!("const TERM_WIDTH_{name}: Slice[u8]=b\"");
    for x in data {
        print!("\\x{x:02x}");
    }
    println!("\"");
}
fn main() {
    let mut states = vec![WidthInfo::DEFAULT];
    let mut classes = vec![0u8; 0x110000];
    let mut reps = vec![];
    let mut index = 0;
    let mut ids = HashMap::new();
    ids.insert(WidthInfo::DEFAULT.bits(), 0u8);
    while index < states.len() {
        let mut partition = HashMap::new();
        reps.clear();
        let state = states[index];
        for c in (0..=0x10ffff).filter_map(char::from_u32) {
            let (w, after) = lookup::width_in_str(c, state);
            let id = *ids.entry(after.bits()).or_insert_with(|| {
                if after == WidthInfo::DEFAULT {
                    return 0;
                }
                let id = u8::try_from(states.len()).unwrap();
                states.push(after);
                id
            });
            let cell = &mut classes[c as usize];
            *cell = *partition.entry((*cell, w, id)).or_insert_with(|| {
                reps.push(c);
                u8::try_from(reps.len() - 1).unwrap()
            });
        }
        index += 1;
    }
    let mut changes = vec![];
    let mut previous = None;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let class = classes[c as usize];
        if previous != Some(class) {
            changes.extend_from_slice(&((c as u32) << 8 | u32::from(class)).to_le_bytes());
            previous = Some(class);
        }
    }
    let mut rows = vec![];
    for c in &reps {
        for state in &states {
            let (w, next) = lookup::width_in_str(*c, *state);
            rows.push((w + 1) as u8);
            rows.push(ids[&next.bits()]);
        }
    }
    println!("// unicode-width 0.2.3 non-CJK classes and transitions. See oracle/width_table.rs.");
    println!("const TERM_WIDTH_COUNT: u32={}", states.len());
    literal("CHANGES", &changes);
    literal("STATES", &rows);
}
