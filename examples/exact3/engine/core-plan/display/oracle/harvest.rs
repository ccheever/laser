// Use the complete style roster walked by schema_entries_have_one_disposition_and_no_stale_positive_rows.
use exact_core_plan::{tier2_carried_style, vocab::StyleId};

fn main() {
    let mut ids = StyleId::ALL.map(|s| s as u32).to_vec();
    ids.extend([256, 65535, 65536, u32::MAX]);
    let mut seed = 0x1709u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ids.push(seed);
    }
    for id in ids {
        println!("carried\t{id}\t{}", u8::from(tier2_carried_style(id)));
    }
}
