// The scratch crate provides the public records, constants and tests.
// Calls cross the generated ABI at run time, including calls from delta.rs.
use exact_scene::Snapshot;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

#[allow(clippy::too_many_arguments)]
pub fn pack_traits(
    capitalization: u32,
    keyboard: u32,
    returnkey: u32,
    content: u32,
    correction_off: bool,
    spelling_off: bool,
    secure: bool,
    placeholder_coloured: bool,
) -> u32 {
    k::ah_fields_pack_traits(
        capitalization,
        keyboard,
        returnkey,
        content,
        correction_off,
        spelling_off,
        secure,
        placeholder_coloured,
    )
    .unwrap()
}

pub fn unpack_traits(word: u32, color: u32) -> DecodedFieldHints {
    let mut dst = [0; 9];
    assert!(k::ah_fields_unpack_traits(word, color, &mut dst).unwrap());
    DecodedFieldHints {
        capitalization: dst[0],
        keyboard: dst[1],
        returnkey: dst[2],
        content: dst[3],
        correction_off: dst[4] != 0,
        spelling_off: dst[5] != 0,
        secure: dst[6] != 0,
        placeholder_coloured: dst[7] != 0,
        placeholder_color: dst[8],
    }
}

pub fn encode_field_hints(
    buf: &mut Vec<u8>,
    snapshot: &Snapshot,
    node: u32,
    dark: bool,
    seed_drop: bool,
    dynamic: Option<u32>,
) {
    #[cfg(exact_native)]
    let rows: Vec<_> = snapshot
        .rows::<exact_scene::FieldHints>()
        .values()
        .flat_map(|(h, _)| {
            [
                h.node,
                h.capitalization,
                h.keyboard,
                h.returnkey,
                h.content,
                h.correction_off,
                h.spelling_off,
                h.secure,
                h.coloured,
                h.light,
                h.dark,
            ]
        })
        .collect();
    #[cfg(not(exact_native))]
    let rows = {
        let _ = snapshot;
        Vec::<u32>::new()
    };
    let mut dst = [0u8; 9];
    let len = k::ah_fields_encode_field_hints(
        &rows,
        node,
        cfg!(exact_native),
        dark,
        seed_drop,
        dynamic.is_some(),
        dynamic.unwrap_or_default(),
        &mut dst,
    )
    .unwrap();
    buf.extend_from_slice(&dst[..usize::try_from(len).unwrap()]);
}

pub fn decode_utf16_strict(units: &[u16]) -> Option<String> {
    let raw: Vec<_> = units.iter().flat_map(|u| u.to_le_bytes()).collect();
    let mut bytes = vec![0; units.len() * 3];
    let n = k::ah_fields_decode_utf16_strict(&raw, &mut bytes).unwrap();
    if n == -2 {
        return None;
    }
    bytes.truncate(usize::try_from(n).unwrap());
    Some(String::from_utf8(bytes).unwrap())
}

impl FieldReconcileState {
    fn step(&mut self, op: u32, text: &str, queued: bool) -> bool {
        let prior = [
            self.live_text.as_str(),
            self.last_dispatched_text.as_str(),
            self.last_applied_engine_text.as_str(),
            self.pending_engine_text.as_deref().unwrap_or(""),
        ];
        let mut state = [
            prior[0].len() as u64,
            prior[1].len() as u64,
            prior[2].len() as u64,
            prior[3].len() as u64,
            self.pending_engine_text.is_some() as u64,
            self.pending_text_posts as u64,
            self.composing as u64,
            self.engine_edit_queued as u64,
        ];
        let cap = prior.iter().map(|s| s.len()).max().unwrap().max(text.len());
        let [mut live, mut sent, mut applied, mut held] = prior.map(|s| {
            let mut b = s.as_bytes().to_vec();
            b.resize(cap, 0);
            b
        });
        let result = k::ah_fields_reconcile(
            &mut state,
            op,
            text.as_bytes(),
            queued,
            &mut live,
            &mut sent,
            &mut applied,
            &mut held,
        )
        .unwrap();
        assert!(matches!(result, 0 | 1));
        let take = |mut b: Vec<u8>, n: u64| {
            b.truncate(usize::try_from(n).unwrap());
            String::from_utf8(b).unwrap()
        };
        self.live_text = take(live, state[0]);
        self.last_dispatched_text = take(sent, state[1]);
        self.last_applied_engine_text = take(applied, state[2]);
        self.pending_engine_text = (state[4] != 0).then(|| take(held, state[3]));
        self.pending_text_posts = usize::try_from(state[5]).unwrap();
        self.composing = state[6] != 0;
        self.engine_edit_queued = state[7] != 0;
        result != 0
    }

    pub fn on_user_type(&mut self, text: &str) -> bool {
        self.step(1, text, false)
    }
    pub fn on_engine_text(&mut self, text: &str) -> bool {
        self.step(2, text, false)
    }
    pub fn on_post_complete(&mut self, queued: bool) -> bool {
        self.step(3, "", queued)
    }
    pub fn on_composition_ended(&mut self) -> bool {
        self.step(4, "", false)
    }
}
