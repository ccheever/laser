#[allow(dead_code)]
mod build;
#[allow(unused)]
mod k {
    include!("sw.rs");
}
use serde_json::Value;

include!("fuzz_extra.rs");
include!("fuzz_wire.rs");
include!("fuzz_restore.rs");
include!("fuzz_payload.rs");
include!("fuzz_paths.rs");
include!("fuzz_change.rs");
fn main() {
    let mut seed = 0x51a5_0f33u32;
    let mut buf = [b'0'; 65];
    let mut out = [0u8; 96];
    let mut count = 0u32;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        for (j, v) in buf.iter_mut().enumerate() {
            *v = b"0123456789abcdefABCDEF"[(seed.rotate_left(j as u32) % 22) as usize];
        }
        let size = match seed & 31 {
            0 => 63,
            1 => 65,
            _ => 64,
        };
        if i % 4 != 0 {
            buf[(seed >> 8) as usize % 64] = (seed >> 20) as u8;
        }
        let bytes = &buf[..size];
        let value = std::str::from_utf8(bytes).map_or(Value::Null, |s| Value::String(s.to_owned()));
        let expected = build::key(&value);
        let n = k::sw_receipt(bytes, &mut out).unwrap();
        let actual = String::from_utf8(out[..n.unsigned_abs() as usize].to_vec()).unwrap();
        assert_eq!(
            if n > 0 { Ok(actual) } else { Err(actual) },
            expected,
            "case {i} {bytes:?}"
        );
        count += 1;
    }
    exercise(count);
    let mut result=wire_cases(count);
    result["generated_each_receipt_id_manifest"]=count.into();
    result["generated_restore"]=restore_cases(count).into();
    result["generated_manifest_shapes"]=manifest_shapes(count).into();
    result["generated_payload"]=count.into();
    result["unit_answers"]=payload_cases(count).into();
    result["direct_reply_without_json_tree"]=count.into();
    result["generated_overlay_paths"]=count.into();
    result["source_overlays"]=paths::exercise(count).into();
    result["wide_changes"]=wide_changes();
    println!("{result}");
}
