use ss_bindings::ffi as demo_ffi;
pub fn demo_manifest() -> EnvelopeManifest {
    let mut buf = [0; 512];
    let mut m = [0; 30];
    assert_ne!(demo_ffi::ss_demo_manifest(&mut buf, &mut m).unwrap(), 0);
    let string = |i: usize| {
        let a = m[i] as u32 as usize;
        std::str::from_utf8(&buf[a..a + (m[i] >> 32) as usize])
            .unwrap()
            .to_owned()
    };
    EnvelopeManifest {
        linked_primitives: (7..16).map(string).collect(),
        forma_tokens: (16..19).map(string).collect(),
        components: vec![ComponentSignature {
            name: string(19),
            schema_hash: m[20],
            props: vec![(string(27), string(28))],
            slots: vec![string(29)],
        }],
        server_actions: (24..27).map(string).collect(),
        server_action_params: BTreeMap::new(),
    }
}
pub fn demo_envelope_digest() -> u64 {
    demo_ffi::ss_demo_envelope_digest().unwrap()
}
pub fn compile_demo_screen(
    section: &str,
    revision: u32,
    clicks: u32,
    unknown: bool,
) -> CompiledScreen {
    let mut rows = vec![0; 144];
    let mut pool = vec![0; 4096];
    let mut keys = [0; 2];
    let r = demo_ffi::ss_compile_demo_screen(
        section.as_bytes(),
        revision,
        clicks,
        unknown,
        &mut rows,
        &mut pool,
        &mut keys,
    )
    .unwrap();
    assert_ne!(r, 0);
    rows.truncate(r as u32 as usize * 12);
    pool.truncate((r >> 32) as usize);
    let string = |word: u64| {
        let i = word as u32 as usize;
        std::str::from_utf8(&pool[i..i + (word >> 32) as usize])
            .unwrap()
            .to_owned()
    };
    ScreenTemplate::new(string(keys[0]), string(keys[1]), demo_envelope_digest())
        .compile_rows(revision, pool, rows, 1)
        .unwrap()
}
pub fn build_screen_x3rs(section: &str, revision: u32, clicks: u32, unknown: bool) -> Vec<u8> {
    compile_demo_screen(section, revision, clicks, unknown).skeleton_bytes
}
pub fn compile_demo_screen_session(section: &str, unknown: bool) -> ScreenSession {
    ScreenSession::new(compile_demo_screen(section, 1, 0, unknown))
}
pub fn build_screen_x3rs_stream(
    section: &str,
    revision: u32,
    clicks: u32,
    unknown: bool,
    client: Option<u64>,
    seq: u64,
) -> Vec<u8> {
    let base = compile_demo_screen(section, 1, 0, unknown);
    let mut dst = vec![0; base.stream_bytes.len() + 520];
    let r = demo_ffi::ss_demo_stream(
        section.as_bytes(),
        revision,
        clicks,
        base.skeleton_id,
        client.unwrap_or(0),
        seq,
        client.is_some(),
        base.slots["summary"].into(),
        base.slots["island_status"].into(),
        &base.init_bytes,
        &base.skeleton_bytes,
        &base.done_bytes,
        &mut dst,
    )
    .unwrap();
    assert_eq!(r as u32, 0);
    dst.truncate((r >> 32) as usize);
    dst
}
pub fn build_screen_x3rs_push_frames(
    section: &str,
    revision: u32,
    clicks: u32,
    unknown: bool,
    seq: u64,
) -> (u64, Vec<u8>, Vec<u8>, Vec<u8>) {
    let base = compile_demo_screen(section, 1, 0, unknown);
    let mut dst = vec![0; 512];
    let r = demo_ffi::ss_demo_delta(
        section.as_bytes(),
        revision,
        clicks,
        base.skeleton_id,
        seq,
        base.slots["summary"].into(),
        base.slots["island_status"].into(),
        &mut dst,
    )
    .unwrap();
    assert_eq!(r as u32, 0);
    dst.truncate((r >> 32) as usize);
    (base.skeleton_id, base.init_bytes, base.skeleton_bytes, dst)
}
