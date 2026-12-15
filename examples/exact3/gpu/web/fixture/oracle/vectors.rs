use exact_gpu_device::*;
fn bytes(s: &[u8]) -> String {
    s.iter().map(|x| format!("\\x{x:02x}")).collect()
}
fn main() {
    let replies = encode_replies(&reply_examples());
    let mut seed = 19u32;
    for (i, n) in [0, 1, 13, 32, replies.len()].into_iter().enumerate() {
        let mut src = replies[..n].to_vec();
        if n < replies.len() {
            for b in &mut src {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *b = (seed >> 24) as u8;
            }
        }
        let mut hex: String = src.iter().map(|b| format!("{b:02x}")).collect();
        hex.push('\n');
        println!("pub fn test_wf_hex_{i}() -> bool:\n\tvar dst: FixedArray[u8, {}]=fixed_new()\n\tlet n=wf_hex(src: b\"{}\", edit dst: dst.as_mut_slice())\n\treturn n=={} and dst.as_slice().eq_at(0, b\"{}\")",hex.len(),bytes(&src),hex.len(),bytes(hex.as_bytes()));
    }
    let schema = reply_schema();
    let hex = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/reply-cases.hex.txt"
    ))
    .unwrap();
    assert_eq!(
        hex.trim(),
        replies
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    assert_eq!(schema, include_str!("../../reply-schema.mjs"));
    for (i, file) in [schema, hex].iter().enumerate() {
        println!("pub fn test_wf_file_{i}() -> bool:\n\tvar dst: FixedArray[u8, {}]=fixed_new()\n\tlet n=wf_file(which: {i}, edit dst: dst.as_mut_slice())\n\tif n!={} or not dst.as_slice().eq_at(0, b\"{}\"): return false\n\treturn not dst.as_slice().eq_at(0, b\"{}\")",file.len(),file.len(),bytes(file.as_bytes()),bytes(&file.as_bytes()[1..]));
    }
    use exact_gpu_web_fixture::*;
    let mut emit = |call: String, frame: Frame| {
        let wire = encode(&frame);
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        println!("pub fn test_wf_frame_{seed}() -> bool:\n\tvar dst: FixedArray[u8, {}]=fixed_new()\n\tlet n={call}, edit dst: dst.as_mut_slice())\n\treturn n=={} and dst.as_slice().eq_at(0, b\"{}\")", wire.len(),wire.len(),bytes(&wire));
    };
    emit("wf_scene(g: 1".into(), scene(1));
    for (kind, k) in [
        (0, 0),
        (1, 0),
        (2, 0),
        (3, 0),
        (3, 4096),
        (5, 0),
        (6, 0),
        (7, 0),
    ] {
        emit(
            format!("wf_case(g: 1, kind: {kind}, k: {k}"),
            case(1, kind, k),
        );
    }
    for (g, id, width, height, slot) in [
        (0, 0, 0, 0, 0),
        (u32::MAX, 7, 1, u32::MAX, 42_949_672),
        (19, 31, 1920, 1080, 3),
    ] {
        emit(
            format!(
                "wf_scene_at(g: {g}, surface: {id}, width: {width}, height: {height}, slot: {slot}"
            ),
            scene_at(g, SurfaceId(id), Size { width, height }, slot),
        );
    }
    std::panic::set_hook(Box::new(|_| {}));
    assert!(std::panic::catch_unwind(|| case(1, 4, 0)).is_err());
    println!("pub fn test_wf_short() -> bool:\n\tvar dst: FixedArray[u8, 1]=fixed_new()\n\tdst[0]=42\n\tif wf_case(g: 1, kind: 4, k: 0, edit dst: dst.as_mut_slice())!=0: return false\n\treturn wf_scene(g: 1, edit dst: dst.as_mut_slice())=={} and dst[0]==42",encode(&scene(1)).len());
}
