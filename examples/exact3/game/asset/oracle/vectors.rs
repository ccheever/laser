#[path="adapter/cases/regressions.rs"] mod regressions;
include!("limits.rs");
include!("state.rs");
include!("fixtures.rs");
use exact_game_asset::model_picture::{Encoding, CLASSES};
fn send(group: &str, row: &[u8]) {
    print!("{group} ");
    for b in row {
        print!("{b:02x}");
    }
    println!();
}
fn main() {
    fixtures();
    regressions::run(send);
    limits();
    seeded();
    state();
    tables();
    composition();
    schemas();
    examples();
    projections();
    encodings();
    row_edges();
    model_cases();
    audit_edges();
    second_audit();
    fact_probes();
    bundle_edges();
    model_arrivals();
    third_audit();
    shelf_frames();
    fourth_round();
    rect_writer();
    inside_and_visits();
    for bytes in [models::triangle(),models::animated_triangle()] {
        let owner=exact_game_asset::animation::OwnedAnimatedModel::read(bytes).unwrap();
        let start=owner.view().geometry.vertices().as_ptr() as usize-owner.bytes().as_ptr() as usize;
        send("owner",&[&(start as u32).to_le_bytes()[..],owner.bytes()].concat());
    }
    // compressed_model_picture.rs, all classes and all mips.
    let mut seed = 92421u32;
    for enc in Encoding::PRIORITY {
        for side in CLASSES
            .into_iter()
            .flat_map(|n| (0..=n.ilog2()).map(move |s| n >> s))
            .chain([0, 3, 7, 255, 1025])
            .chain((0..32).map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                seed >> 8
            }))
        {
            let mut row = vec![
                enc as u8,
                enc.block_size() as u8,
                enc.bytes_per_block() as u8,
            ];
            row.extend(side.to_le_bytes());
            row.extend((enc.level_bytes(side) as u64).to_le_bytes());
            row.extend((enc.chain_bytes(side) as u64).to_le_bytes());
            send("chain", &row);
        }
    }
}
