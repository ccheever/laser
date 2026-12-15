use crate::{table_id, Plan};
use plan_codec_k::ffi;
include!("projection.rs");
include!("errors.rs");

pub(super) fn masks(p: &Plan) -> ([u64; 4], Vec<u8>) {
    let mut flags = [0; 4];
    let mut pairs = vec![0; 9 * table_id::COUNT];
    let n = ffi::plan_adapter_masks(&row_counts(p), &mut flags, &mut pairs).unwrap();
    assert!(n > 0);
    pairs.truncate((n - 1) as usize);
    (flags, pairs)
}

fn columns(p: &Plan) -> ([u64; 6], Vec<u8>, Vec<u8>) {
    let fields = [
        p.kernel_schema_digest,
        p.compiler_identity,
        p.router.map_or(u32::MAX, |x| x.0).into(),
        p.locale.map_or(u32::MAX, |x| x.0).into(),
        p.format.map_or(u32::MAX, |x| x.0).into(),
        p.snapshot_refresh.map_or(u32::MAX, |x| x.0).into(),
    ];
    let mut text = Vec::new();
    for s in [
        p.app_id.as_str(),
        p.snapshot_entry.as_str(),
        p.surface.as_str(),
    ]
    .into_iter()
    .chain(p.strings.iter())
    {
        text.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        text.extend(s.as_bytes());
    }
    (fields, sem_rows(p), text)
}

pub(super) fn validate(p: &Plan, mask: u128) -> Result<(), PlanError> {
    let (fields, rows, text) = columns(p);
    let present = presence(p);
    let mut scratch = Vec::new();
    let mut result = [0; 10];
    loop {
        let tag = ffi::plan_adapter_validate(
            &fields,
            &rows,
            &text,
            &p.data,
            &p.code,
            &present,
            mask as u64,
            (mask >> 64) as u64,
            &mut scratch,
            &mut result,
        )
        .unwrap();
        if tag == 36 && result[9] as usize > scratch.len() {
            scratch.resize(result[9] as usize, 0);
            continue;
        }
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| eprintln!("K plan validation returned"));
        return if tag == 0 {
            Ok(())
        } else {
            Err(rejection(tag, &result, &[]))
        };
    }
}

pub(super) fn image(p: &Plan, structure: bool) -> (Vec<u8>, Vec<bool>) {
    let (fields, rows, text) = columns(p);
    let present = presence(p);
    let mut values = if structure {
        vec![0; p.strings.len()]
    } else {
        Vec::new()
    };
    let mut dst = Vec::new();
    loop {
        let status = ffi::plan_adapter_image(
            &fields,
            &rows,
            &text,
            &p.data,
            &p.code,
            &present,
            structure,
            &mut values,
            &mut dst,
        )
        .unwrap();
        if status >> 32 != 0 {
            let id = ((status >> 32) - 1) as u8;
            panic!("table `{}` exceeds Format-7 24-bit row limit", table_id::name(id));
        }
        let n = status as usize;
        assert!(n > 0);
        if n <= dst.len() {
            assert_eq!(n, dst.len());
            break;
        }
        dst.resize(n, 0);
    }
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| eprintln!("K plan image returned"));
    (dst, values.into_iter().map(|x| x != 0).collect())
}
