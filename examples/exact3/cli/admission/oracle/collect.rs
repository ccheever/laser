// Project each provider variant to its declaration ordinal and numeric IDs.
// In the full differential the generated module also uses the actual enum.
use std::collections::{BTreeMap, BTreeSet};
type AdmissionSite = [u32; 3];
include!("callback.rs");

fn main() {
    let mut sites = Sites::new();
    let mut order = Vec::new();
    let mut seed = 0x33cafe1u32;
    let mut events = vec![
        ("abc", [6, u32::MAX, 0]),
        ("", [0, 1, 0]),
        ("abc", [6, u32::MAX, 0]),
        ("abc", [1, 0, 3]),
        ("a", [2, 7, 0]),
        ("abc", [1, 0, 2]),
        ("abc", [1, 2, 0]),
        ("é", [4, 5, 0]),
        ("", [0, 0, 0]),
        ("abc", [6, u32::MAX, 0]),
    ];
    for tag in 0..7 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        events.push((["a", "", "abc", "é"][seed as usize % 4],
                     [tag, seed, if matches!(tag, 1 | 5) { seed >> 1 } else { 0 }]));
    }
    for (key, id) in events {
        if !sites.contains_key(key) {
            order.push(key);
        }
        collect(&mut sites, id, key);
        let mut keys = Vec::new();
        let mut rows = Vec::new();
        for &k in &order {
            keys.extend((k.len() as u32).to_le_bytes());
            keys.extend(k.as_bytes());
            rows.push(sites[k].len() as u32 * 3);
            for entry in &sites[k] {
                rows.extend(*entry);
            }
        }
        let hex = |v: &[u8]| v.iter().map(|x| format!("{x:02x}")).collect::<String>();
        let words = |v: &[u32]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
        println!("{}\t{}\t{}\t{}", hex(key.as_bytes()), words(&id), hex(&keys), words(&rows));
    }
}
