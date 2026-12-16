include!("session.rs");
use std::collections::BTreeMap;

fn main() {
    let mut table = SesLaunchStreams::default();
    let mut rows = [SesLaunchStream::default(); 130];
    let mut index = SesLaunchIndex::default();
    let mut nodes = [SesLaunchNode::default(); 130];
    let mut map = BTreeMap::new();
    let mut handles = [None; 130];
    let mut seed = 61u64;
    let mut count = [0u32; 3];
    for i in 0..std::env::args().nth(1).unwrap().parse::<u32>().unwrap() {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let id = ((seed >> 33) % 65) + ((seed & 1) << 56);
        let op = (seed >> 32) as u32 % 3;
        count[op as usize] += 1;
        let slot = ses_launch_stream(&mut table, &mut rows, op, id).unwrap();
        assert_eq!(
            ses_launch_index(&mut index, &mut nodes, op, id).unwrap(),
            slot,
            "{i} {id} {op}"
        );
        assert_eq!(index.count, table.count);
        let cell = slot.checked_sub(1).map(|v| v as usize);
        match op {
            0 => assert_eq!(
                handles[cell.unwrap()].replace(i),
                map.insert(id, i),
                "{i} {id}"
            ),
            1 => assert_eq!(
                cell.and_then(|i| handles[i].take()),
                map.remove(&id),
                "{i} {id}"
            ),
            _ => {
                let expected = if id < map.len() as u64 {
                    map.values().nth(id as usize).copied()
                } else {
                    None
                };
                assert_eq!(cell.and_then(|i| handles[i]), expected, "{i} {id}");
            }
        }
        assert_eq!(table.count as usize, map.len());
        if i % 37 == 0 {
            for (rank, (&key, &value)) in map.iter().enumerate() {
                assert_eq!(rows[rank].id, key, "{i}");
                assert_eq!(handles[rows[rank].slot as usize - 1], Some(value), "{i}");
            }
        }
    }
    let mut many = SesLaunchIndex::default();
    let mut loan = Vec::new();
    for key in 0..16384u64 {
        assert_eq!(ses_launch_index(&mut many, &mut loan, 0, key).unwrap(), 0);
        loan.push(SesLaunchNode::default());
        assert_eq!(
            ses_launch_index(&mut many, &mut loan, 0, key).unwrap() as u64,
            key + 1
        );
    }
    for key in 0..loan.len() as u64 {
        assert_eq!(
            ses_launch_index(&mut many, &mut loan, 2, 0).unwrap() as u64,
            key + 1
        );
        assert_eq!(
            ses_launch_index(&mut many, &mut loan, 1, key).unwrap() as u64,
            key + 1
        );
    }
    assert_eq!(many.count, 0);
    println!("{} {} {}", count[0], count[1], count[2]);
}
