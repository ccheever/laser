use exact_plan::{builder::PlanBuilder, table_id, CodeError, Plan, PlanError, RegionKind};
mod codec_k;

fn main() {
    use plan_codec_k::ffi;
    let mut constants = [0; 17];
    let count = ffi::plan_adapter_catalog(&mut constants).unwrap() as usize;
    assert_eq!(count, table_id::COUNT);
    assert_eq!(constants[0], u64::from(exact_plan::MAX_TABLE_ROWS));
    assert_eq!(constants[1], u64::from(exact_plan::HEADER_EXT_FEATURES));
    assert_eq!(
        constants[2],
        u64::from(exact_plan::HEADER_COMPILER_IDENTITY)
    );
    for (pair, mask) in constants[3..].chunks_exact(2).zip([
        table_id::BASE_MASK,
        table_id::COMPONENT_MASK,
        table_id::FRAMES_MASK,
        table_id::PAGINATED_MASK,
        table_id::CORE_MASK,
        table_id::OPTIONAL_MASK,
        table_id::ALL_MASK,
    ]) {
        assert_eq!(u128::from(pair[0]) | (u128::from(pair[1]) << 64), mask);
    }
    for id in 0..=u8::MAX {
        let mut buf = [0; 255];
        let n = ffi::plan_table_name(id.into(), &mut buf).unwrap() as usize;
        assert_eq!(&buf[..n], table_id::name(id).as_bytes());
        assert_eq!(
            ffi::plan_codec_table_digest(id.into()).unwrap(),
            table_id::table_digest(id)
        );
    }
    let mut p = PlanBuilder::new(1, 2).finish().unwrap();
    p.strings.push("wire");
    assert_eq!(codec_k::validate(&p, table_id::ALL_MASK), p.validate());
    let mut scratch = [0; 256];
    let mut result = [0; 24 + 3 * table_id::COUNT];
    let mut cells = [0; 256];
    let mut owned = [0; 2048];
    let encoded = p.encode();
    let code = plan_codec_k::ffi::plan_adapter_decode(
        &encoded,
        table_id::ALL_MASK as u64,
        (table_id::ALL_MASK >> 64) as u64,
        0,
        &[],
        false,
        &mut scratch,
        &mut result,
        &mut cells,
        &mut owned,
    )
    .unwrap();
    assert_eq!(code, 0);
    assert_eq!(result[11], p.kernel_schema_digest);
    let pool = codec_k::span(&owned, result[23]);
    for (s, &offset) in p.strings.iter().zip(&cells) {
        let start = offset as usize;
        assert_eq!(&pool[start..start + s.len()], s.as_bytes());
    }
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
    // A caller can forge an ID that collides with the absent sentinel.
    // Header references take priority over an invalid optional row field.
    p.stack_members.push(exact_plan::StackMembersRow {
        kind: exact_plan::StackMemberKind::Serif,
        family: Some(exact_plan::FamiliesId(u32::MAX)),
    });
    for i in 0..5 {
        let v = Some(exact_plan::SlotsId(u32::MAX));
        match i {
            1 => p.snapshot_refresh = Some(exact_plan::SourcesId(u32::MAX)),
            2 => p.format = v,
            3 => p.locale = v,
            4 => p.router = v,
            _ => {}
        }
        let expected = p.validate();
        assert!(expected.is_err());
        assert_eq!(codec_k::validate(&p, table_id::ALL_MASK), expected);
        assert_eq!(codec_k::image(&p, false).0, p.encode());
        assert_eq!(codec_k::image(&p, true).0, p.structure());
    }
}
