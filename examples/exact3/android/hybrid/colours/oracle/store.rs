// Direct table oracle for the same per-node keys used by material.rs.
#[test]
fn ah_colour_store_sequence() {
    use std::collections::HashMap;
    let mut keys = HashMap::<u32, [u32; 4]>::new();
    let mut x = Vec::new();
    let mut y = Vec::new();
    let mut step = |op: u32, id: u32, row: [u32; 4]| {
        x.extend([op, id]);
        x.extend(row);
        let mut data = row;
        let result = match op {
            0 | 2 => {
                let found = if op == 0 {
                    keys.get(&id).copied()
                } else {
                    keys.remove(&id)
                };
                if let Some(old) = found {
                    data = old;
                    1
                } else {
                    0
                }
            }
            1 => {
                keys.insert(id, row);
                1
            }
            3 => {
                keys.clear();
                1
            }
            4 => keys.len() as u32,
            _ => unreachable!(),
        };
        y.push(result);
        y.extend(data);
    };
    for (i, key) in [0, u32::MAX, 0x80000000, 1, 7, 0x80000001, 0x80000010, 12, 8]
        .into_iter()
        .enumerate()
    {
        step(1, key, [1, i as u32, 87, 123]);
        step(4, 0, [0; 4]);
    }
    step(1, 7, [2, 1, 44, 55]);
    for key in [
        0,
        u32::MAX,
        1,
        7,
        0x80000010,
        0x80000000,
        0x80000001,
        8,
        12,
        13,
    ] {
        step(0, key, [0; 4]);
        step(2, key, [0; 4]);
        step(0, key, [21; 4]);
    }
    step(4, 0, [0; 4]);
    step(1, 1, [3, 2, 1, 0]);
    step(3, 0, [0; 4]);
    step(0, 1, [0; 4]);
    crate::dynamic_colours::record(7, &x, &y);
}
