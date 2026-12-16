#![allow(unused_imports,dead_code)]
include!(concat!(env!("W"),"/abi/catalogue.rs"));

pub fn encode(parts:&[impl AsRef<str>])->(Vec<u8>,Vec<u32>){
    let mut data=Vec::new();
    let ends=parts.iter().map(|s|{
        data.extend_from_slice(s.as_ref().as_bytes());
        u32::try_from(data.len()).unwrap()
    }).collect();
    (data,ends)
}
pub fn write(call:impl FnMut(&mut [u8])->Result<i64,LaserError>)->String{
    String::from_utf8(bytes(call)).unwrap()
}
pub fn bytes(mut call:impl FnMut(&mut [u8])->Result<i64,LaserError>)->Vec<u8>{
    let mut bytes=vec![0;512];
    let mut n=call(&mut bytes).unwrap();
    if n<0 {
        bytes.resize(u32::try_from(-n).expect("invalid writer size") as usize,0);
        n=call(&mut bytes).unwrap();
        assert_eq!(n as usize,bytes.len());
    }
    bytes.truncate(usize::try_from(n).unwrap());
    bytes
}
pub fn frames(mut row:&[u8])->impl Iterator<Item=(u8,&[u8])>{
    std::iter::from_fn(move||{
        let tag=*row.first()?;
        let n=u32::from_le_bytes(row[1..5].try_into().unwrap()) as usize;
        let (part,tail)=row[5..].split_at(n);
        row=tail;
        Some((tag,part))
    })
}
pub fn reason(code:u32)->Option<&'static str>{
    if code==0{return None}
    Some(["compiler wrapper","compiler outside the toolchain or SDK","linker outside the toolchain or SDK",
        "external ICU data directory","external Cargo build directory","response file flags","profile-guided flags","unreadable Cargo configuration","Cargo configuration adds files or environment",
        "Cargo configuration overrides dependency paths","release configuration may change Cargo metadata"][code as usize-1])
}
pub fn config(data:&[u8], mode:u32)->u32 {
    let mut words=vec![0;16*(data.len()+2)];
    let code=at_catalogue_config(data,mode,&mut words,&mut vec![0;data.len()]).unwrap();
    assert_ne!(code,12,"insufficient TOML event space");
    code
}

// This is the private storage for one K digest. No host compression,
// counters or buffer positions. The host releases it after finalize.
pub struct Stream {
    size: [u64; 1],
    words: [u32; 8],
    pending: [u8; 64],
}

impl Stream {
    pub fn new() -> Self {
        Self { size: [0], words: [0; 8], pending: [0; 64] }
    }

    fn feed(&mut self, data: &[u8], framed: bool) {
        assert!(at_catalogue_feed(data, framed, &mut self.size, &mut self.words, &mut self.pending).unwrap());
    }

    pub fn update(&mut self, data: impl AsRef<[u8]>) {
        self.feed(data.as_ref(), false);
    }

    pub fn finalize(self) -> [u8; 32] {
        let mut out = [0; 32];
        assert!(at_catalogue_finish(&self.size, &self.words, &self.pending, &mut out).unwrap());
        out
    }

    pub fn digest(data: impl AsRef<[u8]>) -> [u8; 32] {
        let mut hash = Self::new();
        hash.update(data);
        hash.finalize()
    }
}

pub fn frame(hash: &mut Stream, data: &[u8]) {
    hash.feed(data, true);
}

impl std::io::Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.update(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
