// Offset and count are host sized. An XST string has a u32 byte count,
// but one record, the body and the reference plan can be larger.
mod fields_wide {
    use super::fields_bindings as k;

    pub(crate) struct Index {
        slots: Vec<[u64; 5]>,
        files: Vec<(usize, usize)>,
    }

    impl Index {
        fn digest(bytes: &[u8], expected: &[u8], page: usize) -> bool {
            let mut state = [0; 8];
            let mut rest = bytes;
            loop {
                let (head, next) = rest.split_at(page.min(rest.len()));
                let last = next.is_empty();
                if !k::ce_fields_sha_page(head, bytes.len() as u64,
                    rest.len() == bytes.len(), last, expected, &mut state).unwrap() {
                    return false;
                }
                if last { return true; }
                rest = next;
            }
        }

        fn visit(&mut self, row: &[u64;5], insert: bool) -> Option<[u64;5]> {
            for attempt in 0..self.slots.len() {
                let i = k::ce_fields_xst_probe(row[0],row[1],
                    self.slots.len() as u64, attempt as u64).unwrap() as usize;
                let slot = &mut self.slots[i];
                match k::ce_fields_xst_visit(row, insert, slot).unwrap() {
                    0 => return None,
                    1 => return Some(*slot),
                    2 => continue,
                    _ => unreachable!(),
                }
            }
            unreachable!("the index always has a spare slot")
        }

        pub(crate) fn read(bytes: &[u8], plan: &[u8], page: usize) -> Result<Self, u32> {
            let prefix = &bytes[..36.min(bytes.len())];
            if !k::ce_fields_xst_header(prefix, bytes.len() as u64).unwrap() { return Err(2); }
            if !Self::digest(plan, &prefix[4..], page) { return Err(3); }
            let (body, checksum) = bytes.split_at(bytes.len()-32);
            if !Self::digest(body, checksum, page) { return Err(2); }
            let frame = |start: usize| {
                let s = &body[start..];
                let n = k::ce_fields_xst_frame(&s[..13.min(s.len())], s.len() as u64).unwrap();
                usize::try_from(n).map_err(|_| 2u32)
            };
            // Count real records first. A single very long source path
            // should not allocate a slot for every 38 bytes.
            let (mut pos, mut count) = (36, 0);
            loop {
                let n = frame(pos)?;
                if n == 0 { break; }
                pos += n;
                count += 1;
            }
            let mut index = Self { slots: vec![[0; 5]; 2*count+1], files: vec![] };
            pos = 36;
            for _ in 0..count {
                let end = pos + frame(pos)?;
                let mut row = [0;5];
                let path = pos+13;
                if !k::ce_fields_xst_row(&body[pos..path], &body[path..end-24],
                    &body[end-24..end], path as u64, &mut row).unwrap()
                    || index.visit(&row, true).is_some() { return Err(2); }
                pos = end;
            }
            Ok(index)
        }

        pub(crate) fn lookup(&mut self, data: &[u8], decl: u32) -> Option<[u32;4]> {
            let [_,_,pos,n,range] = self.visit(&[1,decl.into(),0,0,0],false)?;
            let span = (pos as usize, (pos+n) as usize);
            let path = &data[span.0..span.1];
            let file = self.files.iter().position(|&(a,b)|
                k::ce_fields_xst_same(&data[a..b],path).unwrap()).unwrap_or_else(|| {
                    let id = self.files.len();
                    self.files.push(span);
                    id
                });
            Some([decl,file as u32,range as u32,(range>>32) as u32])
        }

        pub(crate) fn sources(&self, data: &[u8]) -> Vec<String> {
            self.files.iter().map(|&(a,b)| String::from_utf8(data[a..b].to_vec()).unwrap()).collect()
        }
    }
}
