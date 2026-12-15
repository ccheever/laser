include!(env!("SCHEMA_BINDINGS"));

fn main() {
    let input = include_bytes!(concat!(env!("LANE_ROOT"),"/rust/plan/tables/format.json"));
    let n = input.len();
    let mut dst = vec![0; 2_000_000];
    let mut ends = vec![0; n];
    let mut canonical = vec![0; n];
    let mut tmp = vec![0; n + 64];
    let small = ffi::plan_schema_generate(input, 0, &mut ends, &mut canonical, &mut tmp, &mut dst[..100]).unwrap();
    assert_eq!(small, -1);
    let written = ffi::plan_schema_generate(input, 0, &mut ends, &mut canonical, &mut tmp, &mut dst).unwrap();
    assert!(written > 0, "K refused pinned schema {written}");
    std::fs::write("typed.lsrk", &dst[..written as usize]).unwrap();
}
