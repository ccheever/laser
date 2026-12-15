// Host loans for the segmented K ABI. No field width, endian conversion,
// tab count, key comparison or route digest step is inferred in Rust.
const PAGE: usize = u32::MAX as usize;
impl Fields<'_> {
    fn segmented_digest(&self) -> u64 {
        let mut state = [0; 4];
        let mut strings = self.strings.iter().peekable();
        // The four counts precede the payload in the host representation.
        // K asks for count state[0] whenever its field cursor is zero.
        let mut payload = self.rows.iter().enumerate().skip(4);
        while state[0] < 4 {
            if state[1] == 0 {
                let count = self.rows[state[0] as usize];
                k::ce_windows_digest_step(&mut state, count, &[], false).unwrap();
                continue;
            }
            let (i, &word) = payload.next().unwrap();
            if strings.peek().is_some_and(|(index, _)| *index == i) {
                let mut text = strings.next().unwrap().1;
                while text.len() > PAGE {
                    k::ce_windows_digest_step(&mut state, word, &text[..PAGE], true).unwrap();
                    text = &text[PAGE..];
                }
                k::ce_windows_digest_step(&mut state, word, text, false).unwrap();
            } else {
                k::ce_windows_digest_step(&mut state, word, &[], false).unwrap();
            }
        }
        state[3]
    }
    fn segmented_encode(&self) -> Vec<u8> {
        let mut dst = Vec::new();
        let mut state = [0; 4];
        let mut kind = k::ce_windows_wire_kind(0).unwrap();
        let mut words = self.rows.iter();
        let mut strings = self.strings.iter();
        while kind != 0 {
            let mut s = &[][..];
            let word = match kind {
                3 => 0,
                1 => {
                    words.next().unwrap();
                    s = strings.next().unwrap().1;
                    s.len() as u64
                }
                _ => *words.next().unwrap(),
            };
            let mut buf = [0; 8];
            let n = k::ce_windows_wire_write(kind, word, &mut buf).unwrap();
            dst.extend_from_slice(&buf[..n as usize]);
            dst.extend_from_slice(s);
            kind = k::ce_windows_wire_next(&mut state, word).unwrap();
        }
        assert!(words.next().is_none() && strings.next().is_none());
        dst
    }
}

// Indices address individual loans even when the total exceeds 4 GiB.
type Loan<'a> = (u64, &'a [u8]);
fn merge_pairs<'a>(fields: &mut Vec<Loan<'a>>, start: usize) {
    let n = fields[start].0;
    let mut src: Vec<_> = fields.drain(start + 1..).collect();
    let mut dst = Vec::with_capacity(src.len());
    let mut state = [0; 4];
    loop {
        let (l, r) = (2 * state[2] as usize, 2 * state[3] as usize);
        let key = |i| src.get(i).map_or(&[][..], |v: &Loan| v.1);
        match k::ce_windows_pairs(&mut state, n, key(l), key(r)).unwrap() {
            0 => break,
            1 => dst.extend_from_slice(&src[l..l + 2]),
            2 => dst.extend_from_slice(&src[r..r + 2]),
            3 => {
                std::mem::swap(&mut src, &mut dst);
                dst.clear()
            }
            4 => (),
            _ => unreachable!(),
        }
    }
    fields[start].0 = (dst.len() / 2) as u64;
    fields.extend(dst);
}

fn segmented_decode(mut input: &[u8]) -> Result<Vec<Loan<'_>>, u32> {
    let mut state = [0; 4];
    let mut kind = k::ce_windows_wire_kind(0).unwrap();
    let mut fields = Vec::new();
    let mut params = None;
    loop {
        let mut value = [0];
        let status =
            k::ce_windows_wire_read(kind, &input[..input.len().min(8)], &mut value).unwrap();
        if status != 0 {
            return Err(status);
        }
        if kind == 0 {
            return Ok(fields);
        }
        let word = value[0];
        input = &input[if kind == 8 { 8 } else { 4 }..];
        let mut s = &[][..];
        if kind == 1 {
            let n = (word as usize).min(input.len());
            (s, input) = input.split_at(n);
            let status = k::ce_windows_wire_text(s, word).unwrap();
            if status != 0 {
                return Err(status);
            }
        }
        if state[0] == 14 {
            params = Some(fields.len())
        }
        if kind != 3 {
            fields.push((word, s))
        }
        kind = k::ce_windows_wire_next(&mut state, word).unwrap();
        if state[0] != 15 && state[0] != 16 {
            if let Some(start) = params.take() {
                merge_pairs(&mut fields, start)
            }
        }
    }
}
