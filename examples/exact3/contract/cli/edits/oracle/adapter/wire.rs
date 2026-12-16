fn wire_bytes(write:impl Fn(&mut [u8])->i64) -> Vec<u8> {
    let mut bytes=vec![0;128];
    loop{
        let n=write(&mut bytes);
        if n == -1 {
            let size=(bytes.len()*2).min(u32::MAX as usize);
            assert!(size>bytes.len());
            bytes.resize(size,0);
            continue;
        }
        bytes.truncate(usize::try_from(n).unwrap());
        return bytes;
    }
}

#[derive(Default)]
struct EditsLoan {
    bytes:Vec<u8>,
    rows:Vec<u64>,
}
impl EditsLoan {
    fn string(&mut self,s:&str){
        self.rows.extend([self.bytes.len()as u64,s.len()as u64]);
        self.bytes.extend_from_slice(s.as_bytes());
    }
}

impl DiagnosticFix {
    /// Serialize this fix and its ordered file edits.
    pub fn to_json_value(&self) -> serde_json::Value {
        let mut loan=EditsLoan::default();
        loan.string(&self.title);
        loan.rows.push(self.applicability as u64);
        for f in &self.files {
            loan.string(&f.file);
            loan.string(&f.revision);
            loan.rows.push(f.replacements.len()as u64);
            for r in &f.replacements{
                loan.rows.extend([r.start as u64,r.end as u64]);
                loan.string(&r.text);
            }
        }
        let bytes=wire_bytes(|dst|cli_k::wire::cli_diagnostic_fix_to_json_value(&loan.bytes,&loan.rows,dst).unwrap());
        serde_json::from_slice(&bytes).unwrap()
    }
}
