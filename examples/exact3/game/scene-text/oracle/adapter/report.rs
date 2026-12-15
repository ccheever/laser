    pub fn report(&self)->String {
        let mut records=vec![];
        let mut ends=vec![];
        for d in &self.diagnostics {
            records.extend_from_slice(d.to_string().as_bytes());
            ends.push(u32::try_from(records.len()).unwrap());
        }
        let mut dst=vec![0;records.len()+ends.len()];
        let n=st_k::st_report(&records,&ends,&mut dst).unwrap();
        dst.truncate(usize::try_from(n).unwrap());
        String::from_utf8(dst).unwrap()
    }
}
