use exact_plan::{builder::PlanBuilder, table_id, Plan};
mod codec_k;

fn main() {
    let mut p = PlanBuilder::new(1, 2).finish().unwrap();
    p.strings.push("wire");
    let (flags, pairs) = codec_k::masks(&p);
    let mask = u128::from(flags[0]) | (u128::from(flags[1]) << 64);
    assert_eq!(mask, p.populated_tables_mask());
    assert_eq!(flags[2] != 0, p.uses_components_format());
    assert_eq!(flags[3] != 0, p.uses_frames_format());
    let optional: Vec<_> = pairs
        .chunks_exact(9)
        .map(|pair| {
            (
                table_id::name(pair[0]),
                u64::from_le_bytes(pair[1..].try_into().unwrap()),
            )
        })
        .collect();
    assert_eq!(optional, p.optional_table_digests());
    assert_eq!(codec_k::image(&p, false).0, p.encode());
    assert_eq!(codec_k::image(&p, true).0, p.structure());
}
