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
    let mut rows = snapshot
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
        });
    #[cfg(not(exact_native))]
    let mut rows = {
        let _ = snapshot;
        std::iter::empty::<u32>()
    };
    let mut dst = [0u8; 9];
    loop {
        let window: Vec<_> = rows.by_ref().take(11 * 4096).collect();
        let len = k::ah_fields_encode_field_hints(
            &window,
            node,
            cfg!(exact_native),
            dark,
            seed_drop,
            dynamic.is_some(),
            dynamic.unwrap_or_default(),
            &mut dst,
        )
        .unwrap();
        if len != 1 || window.len() < 11 * 4096 {
            buf.extend_from_slice(&dst[..usize::try_from(len).unwrap()]);
            break;
        }
    }
}

pub fn decode_utf16_strict(units: &[u16]) -> Option<String> {
    let mut remaining = units;
    let mut result = Vec::new();
    loop {
        let n = remaining.len().min(4096);
        let raw: Vec<_> = remaining[..n]
            .iter()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let size = k::ah_fields_utf16_window(&raw, remaining.len() == n).unwrap() as usize;
        let start = result.len();
        result.resize(start + size / 2 * 3, 0);
        let used = k::ah_fields_decode_utf16_strict(&raw[..size], &mut result[start..]).unwrap();
        if used == -2 {
            return None;
        }
        result.truncate(start + usize::try_from(used).unwrap());
        remaining = &remaining[size / 2..];
        if remaining.is_empty() {
            return Some(String::from_utf8(result).unwrap());
        }
        assert!(size > 0);
    }
}

impl FieldReconcileState {
    fn step(&mut self, op: u32, text: &str, queued: bool) -> bool {
        let values = [
            self.live_text.as_str(),
            self.last_dispatched_text.as_str(),
            self.last_applied_engine_text.as_str(),
            self.pending_engine_text.as_deref().unwrap_or(""),
            text,
        ];
        let mut state = [
            0,
            0,
            0,
            0,
            self.pending_engine_text.is_some() as u64,
            self.pending_text_posts as u64,
            self.composing as u64,
            self.engine_edit_queued as u64,
        ];
        let mut streams = values.map(|s| s.as_bytes().chunks(4096));
        let mut differences = 0;
        loop {
            let [_, sent, applied, held, input] = streams
                .each_mut()
                .map(|stream| stream.next().unwrap_or_default());
            differences =
                k::ah_fields_differences(differences, input, sent, applied, held).unwrap();
            if streams[1..].iter().all(|s| s.len() == 0) {
                break;
            }
        }
        let result = k::ah_fields_dispatch(
            &mut state,
            op,
            differences,
            queued,
            usize::MAX as u64,
            env!("AH_OVERFLOW_CHECKS") == "true",
        )
        .unwrap();
        assert!(matches!(result, 0..=2));
        let [live, sent, applied, held] = [0, 1, 2, 3].map(|i| values[state[i] as usize]);
        let next = Self {
            live_text: live.to_owned(),
            last_dispatched_text: sent.to_owned(),
            last_applied_engine_text: applied.to_owned(),
            pending_engine_text: (state[4] != 0).then(|| held.to_owned()),
            pending_text_posts: usize::try_from(state[5]).unwrap(),
            composing: state[6] != 0,
            engine_edit_queued: state[7] != 0,
        };
        *self = next;
        if result == 2 {
            panic!("attempt to add with overflow");
        }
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
