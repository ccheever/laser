pub(crate) struct Shift {
    tag: i32,
    words: [i64; 5],
}

impl Shift {
    pub(crate) fn literal(before: &str, after: &str, token: bool) -> Option<Self> {
        let mut dst = [0; 5];
        let mut size = 64usize;
        loop {
            let tag = web_edits::web_paint_shift(
                before.as_bytes(),
                after.as_bytes(),
                token,
                &mut dst,
                &mut vec![0; size * 5],
                &mut vec![0; size * 11],
                &mut [0; 14],
                &mut vec![0; size],
                &mut vec![0; size * 4],
            )
            .unwrap();
            match tag {
                -1 => size = size.checked_mul(2).expect("lexer workspace"),
                0 => return None,
                1 | 2 => return Some(Self { tag, words: dst }),
                _ => panic!("invalid paint shift status {tag}"),
            }
        }
    }
}

// The parent serializer accepts the K map events without knowing the
// field names, file choice or numeric order of a paint shift.
impl serde::Serialize for Shift {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut text = [0; 39];
        let mut entries = [0; 24];
        let len = web_edits::web_edits_shift_fields(self.tag, &self.words, &mut text, &mut entries)
            .unwrap();
        let bytes = std::str::from_utf8(&text[..usize::try_from(len).unwrap()]).unwrap();
        let mut row = s.serialize_map(Some(entries.len() / 4))?;
        for event in entries.chunks_exact(4) {
            let at = event[0] as usize;
            let key = &bytes[at..at + event[1] as usize];
            match event[2] {
                0 => row.serialize_entry(key, &bytes[event[3] as usize..])?,
                1 => row.serialize_entry(key, &(event[3] as u64))?,
                2 => row.serialize_entry(key, &event[3])?,
                _ => unreachable!(),
            }
        }
        row.end()
    }
}
