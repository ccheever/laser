const NAMES: [&str; 22] = [
    "",
    "Enter",
    "Escape",
    "Tab",
    "Backspace",
    "Delete",
    "ArrowUp",
    "ArrowDown",
    "ArrowRight",
    "ArrowLeft",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "F1",
    "F2",
    "F3",
    "F4",
    "Shift+Tab",
    "",
    "F3",
    "Space",
];

fn project(v: u32, spec: &str) -> Key {
    match v {
        1..=17 => Key::Named(NAMES[v as usize]),
        18 => Key::BackTab,
        19 => Key::Chord(spec.into()),
        20 => Key::Chord("F3".into()),
        0x1000000..=0x110ffff => Key::Char(char::from_u32(v & 0xffffff).unwrap()),
        0x2000000..=0x210ffff => Key::Ctrl(char::from_u32(v & 0xffffff).unwrap()),
        _ => {
            let mut buf = [0; 64];
            let base = if v & 0x1000000 != 0 {
                ""
            } else {
                NAMES[(v & 0xffffff) as usize]
            };
            let n = crate::k::term_keys_mod_chord(v, base.as_bytes(), &mut buf).unwrap();
            Key::Chord(std::str::from_utf8(&buf[..n as usize]).unwrap().into())
        }
    }
}

pub struct Decoder {
    words: [u32; 23],
    paste: Vec<u8>,
}
impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}
impl Decoder {
    pub fn new() -> Self {
        Self {
            words: [0; 23],
            paste: Vec::new(),
        }
    }
    pub fn set_expect_cursor_pos(&mut self, expect: bool) {
        assert!(crate::k::term_keys_set_expect(&mut self.words, expect).unwrap());
    }
    pub fn has_pending_escape(&self) -> bool {
        crate::k::term_keys_pending(&self.words).unwrap()
    }
    pub fn is_in_interaction(&self) -> bool {
        crate::k::term_keys_interaction(&self.words).unwrap()
    }
    pub fn flush_escape(&mut self) -> Option<TermInput> {
        let v = crate::k::term_keys_decoder_flush_escape(&mut self.words).unwrap();
        (v != 0).then(|| TermInput::Key(project(v, "")))
    }
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<TermInput> {
        self.feed_windows(bytes, 1 << 20)
    }
    fn feed_windows(&mut self, bytes: &[u8], limit: usize) -> Vec<TermInput> {
        let mut result = Vec::new();
        let mut offset: usize = 0;
        while offset < bytes.len() {
            let base = offset.saturating_sub(1);
            let stop = offset.saturating_add(limit).min(bytes.len());
            let loan = &bytes[base..stop.saturating_add(2).min(bytes.len())];
            let cap = crate::k::term_keys_room(&self.words, loan.len().try_into().unwrap()).unwrap()
                as usize;
            if self.paste.len() < cap {
                self.paste.resize(cap, 0);
            }
            let mut at = (offset - base).try_into().unwrap();
            let end = (stop - base).try_into().unwrap();
            while at < end {
                let r = if stop == bytes.len() {
                    crate::k::term_keys_decoder_feed(&mut self.words, &mut self.paste, loan, at)
                } else {
                    crate::k::term_keys_window(&mut self.words, &mut self.paste, loan, at, end)
                }
                .unwrap();
                at = (r >> 32) as u32;
                let v = r as u32;
                if v == 0 {
                    assert!(at >= end);
                    break;
                }
                match v {
                    30 => result.push(TermInput::Paste(
                        std::str::from_utf8(&self.paste[..self.words[17] as usize])
                            .unwrap()
                            .into(),
                    )),
                    31 => result.push(TermInput::CursorPos {
                        row: self.words[18] as usize,
                        col: self.words[19] as usize,
                    }),
                    32..=36 => result.push(TermInput::Mouse(MouseEvent {
                        col: self.words[18] as i32,
                        row: self.words[19] as i32,
                        kind: [
                            MouseKind::Down,
                            MouseKind::Up,
                            MouseKind::Move,
                            MouseKind::WheelUp,
                            MouseKind::WheelDown,
                        ][(v - 32) as usize],
                    })),
                    _ => result.push(TermInput::Key(project(v, ""))),
                }
            }
            offset = base + at as usize;
        }
        result
    }
}
