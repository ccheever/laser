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

struct DemoFrames {
    pool: Vec<u8>,
    slots: [u64; 24],
    meta: [u64; 9],
    init: Vec<u8>,
    skeleton: Vec<u8>,
    done: Vec<u8>,
    data: Vec<u8>,
}
impl DemoFrames {
    fn read(
        mode: u32,
        section: &str,
        revision: u32,
        clicks: u32,
        unknown: bool,
        client: Option<u64>,
        seq: u64,
    ) -> Self {
        let mut pool = vec![0; 4096];
        let mut slots = [0; 24];
        let mut meta = [0; 9];
        let mut init = vec![0; 512];
        let mut skeleton = vec![0; 4096];
        let mut done = vec![0; 14];
        let mut data = vec![0; 8192];
        let r = demo_ffi::ss_demo_frames(
            mode,
            section.as_bytes(),
            revision,
            clicks,
            unknown,
            client.is_some(),
            client.unwrap_or(0),
            seq,
            &mut pool,
            &mut meta,
            &mut slots,
            &mut init,
            &mut skeleton,
            &mut done,
            &mut data,
        )
        .unwrap();
        assert_eq!(r as u32, 0);
        init.truncate(meta[6] as usize);
        skeleton.truncate(meta[7] as usize);
        done.truncate(meta[8] as usize);
        data.truncate((r >> 32) as usize);
        Self {
            pool,
            slots,
            meta,
            init,
            skeleton,
            done,
            data,
        }
    }
    fn screen(self) -> CompiledScreen {
        let Self {
            pool,
            slots: named,
            meta,
            init: init_bytes,
            skeleton: skeleton_bytes,
            done: done_bytes,
            data: stream_bytes,
        } = self;
        let mut slots = BTreeMap::new();
        let mut initial_values = BTreeMap::new();
        let string = |word: u64| {
            let at = word as u32 as usize;
            std::str::from_utf8(&pool[at..at + (word >> 32) as usize])
                .unwrap()
                .to_owned()
        };
        for (i, pair) in named.chunks_exact(2).take(meta[5] as usize).enumerate() {
            if pair[0] != u64::MAX {
                slots.insert(string(pair[0]), i as u16);
                initial_values.insert(i as u16, ScalarValue::Str(string(pair[1])));
            }
        }
        let mut budget = exact_engine_wire::DecodeBudget::first_party_remote().track();
        let exact_sdui_wire::Frame::Skeleton { nodes, .. } =
            exact_sdui_wire::decode_x3rs(&skeleton_bytes, &mut budget).unwrap()
        else {
            unreachable!()
        };
        CompiledScreen {
            screen_id: string(meta[0]),
            title: string(meta[1]),
            envelope_digest: meta[2],
            skeleton_id: meta[3],
            version: meta[4] as u32,
            init_bytes,
            skeleton_bytes,
            done_bytes,
            stream_bytes,
            nodes,
            slots,
            initial_values,
        }
    }
}
pub fn compile_demo_screen(
    section: &str,
    revision: u32,
    clicks: u32,
    unknown: bool,
) -> CompiledScreen {
    DemoFrames::read(0, section, revision, clicks, unknown, None, 0).screen()
}
pub fn build_screen_x3rs(section: &str, revision: u32, clicks: u32, unknown: bool) -> Vec<u8> {
    DemoFrames::read(0, section, revision, clicks, unknown, None, 0).skeleton
}
pub fn compile_demo_screen_session(section: &str, unknown: bool) -> ScreenSession {
    ScreenSession::new(DemoFrames::read(1, section, 0, 0, unknown, None, 0).screen())
}
pub fn build_screen_x3rs_stream(
    section: &str,
    revision: u32,
    clicks: u32,
    unknown: bool,
    client: Option<u64>,
    seq: u64,
) -> Vec<u8> {
    DemoFrames::read(2, section, revision, clicks, unknown, client, seq).data
}
pub fn build_screen_x3rs_push_frames(
    section: &str,
    revision: u32,
    clicks: u32,
    unknown: bool,
    seq: u64,
) -> (u64, Vec<u8>, Vec<u8>, Vec<u8>) {
    let f = DemoFrames::read(3, section, revision, clicks, unknown, None, seq);
    (f.meta[3], f.init, f.skeleton, f.data)
}
