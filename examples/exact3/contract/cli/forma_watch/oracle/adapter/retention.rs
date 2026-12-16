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
        let mut slots=vec![0;4*ends.len()+2];
        assert!(fw::cli_fw_index(&bytes,&ends,&mut slots).unwrap()>0);
        Self{bytes,slots}
    }
    fn key(&self, text:&str)->String {
        let mut dst=vec![0;text.len()+4];
        let n=usize::try_from(fw::cli_retention_key(&self.bytes,&self.slots,text.as_bytes(),&mut dst).unwrap()).unwrap();
        match dst[2] {
            1=>"colour".into(),2=>"number".into(),3=>"length".into(),4=>"other".into(),
            5=>{
                let quoted=&text[dst[0] as usize..dst[1] as usize];
                let refs=dst[3..n].chunks_exact(2).map(|x|&text[x[0] as usize..x[1] as usize]).collect::<Vec<_>>().join(" ");
                format!("={quoted:?} [{refs}]")
            }
            _=>unreachable!()
        }
    }
}
