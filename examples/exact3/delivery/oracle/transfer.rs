use super::literal;
use exact_delivery::{verify_blob, Blob, Error};
use std::io::{self, Read};

struct Chunks<'a> {
    data:&'a [u8],
    trace:Vec<u8>,
    cap:usize,
    fail:usize,
    kind:u8,
}
impl Read for Chunks<'_> {
    fn read(&mut self,buf:&mut [u8])->io::Result<usize>{
        let step=self.trace.len()/4;
        self.trace.extend((u16::try_from(buf.len()).unwrap()).to_le_bytes());
        if self.fail==step {
            self.trace.extend([self.kind,0]);
            return Err(match self.kind {
                1=>io::ErrorKind::Interrupted,2=>io::ErrorKind::UnexpectedEof,_=>io::ErrorKind::Other
            }.into());
        }
        let limit=buf.len().min(self.cap);
        let count=self.data.read(&mut buf[..limit])?;
        self.trace.extend([0,count.try_into().unwrap()]);
        Ok(count)
    }
}
pub fn replay(){
    let mut seed=125u32;
    for (n,extra,cap,fail,kind,flip) in [
        (0,0,1,99,0,false),(0,1,1,99,0,false),(3,0,1,0,1,false),
        (4,-1,4,99,0,false),(4,1,4,99,0,false),(4,0,4,1,2,false),
        (4,0,4,1,1,false),(7,0,3,1,3,false),(7,0,3,0,2,false),
        (4,0,4,1,3,false),(4,0,4,99,0,true),(55,0,9,99,0,false),
        (56,0,56,99,0,false),(63,0,17,99,0,false),(64,0,64,99,0,false),
        (65,0,64,99,0,false),(131,0,91,99,0,false),(16385,-16383,2,1,3,false)
    ]{
        let mut data=vec![0; (n+extra) as usize];
        for byte in &mut data {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *byte=(seed>>16) as u8;
        }
        let mut sha256=exact_trust::sha256_bytes(&data);
        if flip {sha256[31]^=1}
        let mut reader=Chunks{data:&data,trace:vec![],cap,fail,kind};
        let answer=match verify_blob(&mut reader,Blob{sha256,bytes:n as u64}){
            Ok(())=>10,Err(Error::BlobLength)=>4,Err(Error::BlobDigest)=>5,
            Err(Error::Io(_))=>6,_=>unreachable!()
        };
        println!("del_expect_stream(data: {},digest: {},length: {n},trace: {},code: {answer})",
                 literal(&data),literal(&sha256),literal(&reader.trace));
    }
    for raw in [[1;32],[255;32],exact_trust::sha256_bytes(b"good")] {
        let hex=exact_delivery::encode_hex(raw);
        for s in [&hex,&hex.to_uppercase(),&hex[..63].to_string()]{
            let ok=exact_delivery::decode_hex(s).is_some();
            println!("del_expect_hex(raw: {},hex: {},input: {},ok: {ok})",literal(&raw),literal(hex.as_bytes()),literal(s.as_bytes()));
        }
    }
}
