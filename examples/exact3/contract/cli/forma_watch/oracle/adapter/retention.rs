#[derive(Default)]
struct Fields {
    text: Vec<u8>,
    rows: Vec<fw::CliFwField>,
    largest: usize,
}
impl Fields {
    fn add(&mut self, tag:u32, s:&str) {
        self.text.extend_from_slice(s.as_bytes());
        self.rows.push(fw::CliFwField{tag,end:self.text.len().try_into().unwrap()});
        self.largest=self.largest.max(s.len());
    }
    fn write(&self, index:&Names)->String {
        let limit=u32::MAX as usize;
        let mut refs=vec![0;self.largest.saturating_add(4).min(limit)];
        let mut out=vec![0;self.text.len().saturating_add(self.rows.len().saturating_mul(10)).max(64).min(limit)];
        loop {
            let n=fw::cli_fw_render(&index.bytes,&index.slots,&self.text,&self.rows,&mut refs,&mut out).unwrap();
            if n== -1 && out.len()<limit {
                out.resize(out.len().saturating_mul(2).min(limit),0);
                continue;
            }
            out.truncate(n.try_into().unwrap());
            return String::from_utf8(out).unwrap()
        }
    }
}

struct Names {
    bytes: Vec<u8>,
    slots: Vec<u32>,
}
impl Names {
    fn new<'a>(names:impl Iterator<Item=&'a str>)->Self {
        let mut bytes=Vec::new();
        let mut ends=Vec::new();
        for name in names {
            bytes.extend_from_slice(name.as_bytes());
            ends.push(bytes.len().try_into().unwrap());
        }
        let cap=ends.len().saturating_mul(4).saturating_add(2).min(u32::MAX as usize-1);
        let mut slots=vec![0;cap];
        assert!(fw::cli_fw_index(&bytes,&ends,&mut slots).unwrap()>0);
        Self{bytes,slots}
    }
}
