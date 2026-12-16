#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("PREBUILT_NATIVE"), "/abi/prebuilt.rs"));
}

fn k_bytes(mut f: impl FnMut(&mut [u8]) -> std::result::Result<i64,k::LaserError>) -> Vec<u8> {
    let n = f(&mut []).unwrap();
    assert!(n < 0);
    let mut buf = vec![0; (-n) as usize];
    assert_eq!(f(&mut buf).unwrap(),-n);
    buf
}
fn k_text(f: impl FnMut(&mut [u8]) -> std::result::Result<i64,k::LaserError>) -> String {
    String::from_utf8(k_bytes(f)).unwrap()
}

struct Sha256([u32;10], [u8;64]);

#[derive(Debug,PartialEq,Eq)]
struct KeyBytes([u8;96]);

impl std::ops::Deref for KeyBytes {
    type Target=[u8];
    fn deref(&self)->&[u8]{&self.0[64..]}
}

impl std::fmt::LowerHex for KeyBytes {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(std::str::from_utf8(&self.0[..64]).unwrap())
    }
}

impl Sha256 {
    fn new() -> Self {
        let mut s=Self([0;10],[0;64]);
        assert!(k::at_prebuilt_hash_init(&mut s.0).unwrap());
        s
    }
    fn update(&mut self,b:impl AsRef<[u8]>) {
        for part in b.as_ref().chunks(u32::MAX as usize) {
            assert!(k::at_prebuilt_hash(&mut self.0,&mut self.1,part,false).unwrap());
        }
    }
    fn frame(&mut self,b:&[u8]) {
        if b.len()>u32::MAX as usize {
            self.update((b.len() as u64).to_le_bytes());
            self.update(b);
        } else {
            assert!(k::at_prebuilt_hash(&mut self.0,&mut self.1,b,true).unwrap());
        }
    }
    fn finalize(self) -> KeyBytes {
        let mut bytes=[0;96];
        assert!(k::at_prebuilt_key(&self.0,&self.1,&mut bytes).unwrap());
        KeyBytes(bytes)
    }
}
