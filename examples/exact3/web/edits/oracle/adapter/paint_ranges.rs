pub(crate) struct Shift {
    file: &'static str,
    start: usize,
    end: usize,
    line: usize,
    column: usize,
    delta: isize,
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
                1 | 2 => {
                    return Some(Self {
                        file: if tag == 1 {
                            "app.contract"
                        } else {
                            "app.forma"
                        },
                        start: dst[0] as usize,
                        end: dst[1] as usize,
                        line: dst[2] as usize,
                        column: dst[3] as usize,
                        delta: dst[4] as isize,
                    })
                }
                _ => panic!("invalid paint shift status {tag}"),
            }
        }
    }
}

// Forward the K descriptor into the design owner's existing serializer.
impl serde::Serialize for Shift {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut row = s.serialize_struct("Shift", 6)?;
        row.serialize_field("file", self.file)?;
        row.serialize_field("start", &self.start)?;
        row.serialize_field("end", &self.end)?;
        row.serialize_field("line", &self.line)?;
        row.serialize_field("column", &self.column)?;
        row.serialize_field("delta", &self.delta)?;
        row.end()
    }
}
