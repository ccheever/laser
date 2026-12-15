include!(env!("SCHEMA_BINDINGS"));

fn main() {
    if let Some(n) = std::env::args().nth(2) {
        return validate(n.parse().unwrap());
    }
    let input = &std::fs::read("format.json").unwrap();
    let n = input.len();
    let mut dst = vec![0; 2_000_000];
    let mut ends = vec![0; n];
    let mut canonical = vec![0; n];
    let mut tmp = vec![0; n + 64];
    let small = ffi::plan_schema_generate(
        input,
        0,
        &mut ends,
        &mut canonical,
        &mut tmp,
        &mut dst[..100],
    )
    .unwrap();
    assert_eq!(small, -1);
    let written =
        ffi::plan_schema_generate(input, 0, &mut ends, &mut canonical, &mut tmp, &mut dst).unwrap();
    assert!(written > 0, "K refused pinned schema {written}");
    std::fs::write("typed.lsrk", &dst[..written as usize]).unwrap();
    let count =
        ffi::plan_schema_generate(input, 2, &mut ends, &mut canonical, &mut tmp, &mut dst).unwrap();
    assert!(count > 0);
    std::fs::write("constants.lsrk", &dst[..count as usize]).unwrap();
    let size =
        ffi::plan_schema_generate(input, 1, &mut ends, &mut canonical, &mut tmp, &mut dst).unwrap();
    assert!(size > 0);
    std::fs::write("compat.rs", &dst[..size as usize]).unwrap();
}

fn validate(count: usize) {
    let raw = std::fs::read("validate.bin").unwrap();
    let mut input = raw.as_slice();
    let mut dst = vec![0; 2_000_000];
    for i in 0..count {
        let n = u32::from_le_bytes(input[..4].try_into().unwrap()) as usize;
        let accepted = input[4] != 0;
        let result = ffi::plan_schema_generate(
            &input[5..5 + n],
            0,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n + 64],
            &mut dst,
        )
        .unwrap();
        assert_ne!(result, -1, "unexpected short buffer in case {i}");
        assert_eq!(accepted, result > 0, "schema {i}, K result {result}");
        if accepted && input[5..5 + n].windows(8).any(|x| x == b"_my_enum") {
            let size = ffi::plan_schema_generate(
                &input[5..5 + n],
                1,
                &mut vec![0; n],
                &mut vec![0; n],
                &mut vec![0; n + 64],
                &mut dst,
            )
            .unwrap();
            assert!(size > 0);
            let generated = std::str::from_utf8(&dst[..size as usize]).unwrap();
            assert!(generated.contains("pub enum _my_enum {"));
        }
        input = &input[5 + n..];
    }
    assert!(input.is_empty());
}
