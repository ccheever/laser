mod k {
    include!("abi/routes.rs");
}
use k::*;
use std::collections::BTreeMap;
fn main() {
    let mut s = 1209u64;
    let mut total = 0;
    for n in 0..=50 {
        let mut want = BTreeMap::new();
        let mut loan = Vec::new();
        for p in 1..=n {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            let slot = ((s >> 32) % 8) as u32;
            let generation = ((s >> 22) % 4) as u32;
            want.insert((slot, generation), p);
            loan.push(CeRoutesSlot {
                slot,
                generation,
                position: 0,
            });
        }
        let mut order = loan.clone();
        for (i, row) in order.iter_mut().enumerate() {
            row.position = i as u32 + 1;
        }
        order.sort_by_key(|r| (r.generation, r.slot));
        ce_routes_map_slots(&mut loan).unwrap();
        assert_eq!(loan, order);
        for id in 0..9 {
            for g in 0..5 {
                assert_eq!(
                    ce_routes_slot(&loan, id, g).unwrap(),
                    want.get(&(id, g)).copied().unwrap_or_default()
                );
                total += 1;
            }
        }
    }
    let mut keys = 0;
    for i in 0..if cfg!(sweep) { 200 } else { 1_000_000 } {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut text = s.to_string();
        keys += 1;
        match i % 4 {
            1 => text.insert(0, '0'),
            2 => text.insert(0, '+'),
            3 => {
                text.pop();
            }
            _ => {}
        }
        assert_eq!(
            ce_routes_top_key(s, text.as_bytes()).unwrap(),
            text == s.to_string()
        );
    }
    println!("{keys} {total}");
}
