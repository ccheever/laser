#[derive(Clone, Debug)]
pub struct TableBuilder {
    image: Vec<u8>,
}

impl Default for TableBuilder {
    fn default() -> Self {
        Self { image: ShaderKeys::default().encode() }
    }
}

fn wire_end(start: usize, selection: &Selection) -> usize {
    let end = start.checked_add(48)
        .and_then(|n| n.checked_add(selection.name.len()))
        .and_then(|n| n.checked_add(selection.words.len().checked_mul(4)?))
        .expect("shader row size overflow");
    u32::try_from(end).expect("shader table exceeds the portable storage limit");
    end
}

fn single(selection: &Selection, row: Row) -> Vec<u8> {
    let mut wire = vec![0; wire_end(12, selection)];
    assert_eq!(k::rc_bundle_begin(1, &mut wire).unwrap(), 12);
    let n = k::rc_bundle_append(k::RcSelection { name: 1, words: 0, count: selection.words.len().try_into().unwrap() },
        selection.name.as_bytes(), &selection.words, &row.key.0, row.text, &mut wire[12..],
    ).unwrap();
    assert_eq!(n as usize + 12, wire.len());
    wire
}

impl TableBuilder {
    pub fn insert(&mut self, selection: Selection, row: Row, from: &str) -> Result<(), String> {
        self.extend(&single(&selection, row), from)
            .map_err(|mut errors| errors.pop().unwrap())
    }

    pub fn merge(&mut self, keys: &ShaderKeys, from: &str) -> Result<(), Vec<String>> {
        self.extend(&keys.encode(), from)
    }

    fn extend(&mut self, keys: &[u8], from: &str) -> Result<(), Vec<String>> {
        let call = |dst: &mut [u8], refused: &mut [u8]| {
            k::rc_table_builder_merge(&self.image, keys, from.as_bytes(), dst, refused).unwrap()
        };
        let size = call(&mut [], &mut []);
        assert_ne!(size, u64::MAX, "shader table exceeds the portable storage limit");
        let mut next = vec![0; usize::try_from(u32::try_from(size & u64::from(u32::MAX)).unwrap()).unwrap()];
        let mut errors = vec![0; usize::try_from(size >> 32).unwrap()];
        assert_eq!(call(&mut next, &mut errors), size);
        self.image = next;
        if errors.is_empty() {
            return Ok(());
        }
        let mut rest = errors.as_slice();
        let mut messages = Vec::new();
        while !rest.is_empty() {
            let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            messages.push(String::from_utf8(rest[4..4+n].to_vec()).unwrap());
            rest = &rest[4+n..];
        }
        Err(messages)
    }

    pub fn table(self) -> ShaderKeys {
        ShaderKeys::decode(&self.image).unwrap().0
    }
}
