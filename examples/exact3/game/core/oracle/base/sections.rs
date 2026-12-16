use exact_game_core::data::{Reader,Writer,DecodeError};
fn main() {
    let mut w=Writer::new();
    for size in [0,1,7,128,255,513] {
        let bytes: Vec<u8> = (0..size).map(|i| (i*37+size) as u8).collect();
        w.section(|w| w.raw(&bytes));
    }
    let bytes=w.as_bytes();
    for b in bytes {eprintln!("{b}");}
    for b in bytes {println!("{b}");}
    for base in [0u64, u32::MAX as u64-2, u64::MAX-bytes.len() as u64] {
        for cut in [0,1,3,4,7,8,9,13,20,149,152,408,412,bytes.len()-1,bytes.len()] {
            eprintln!("{base}");
            eprintln!("{cut}");
            let mut r=Reader::new(&bytes[..cut]);
            let (mut count,mut hash)=(0u64,0u64);
            let mut status=0;
            let mut error=0;
            for _ in 0..6 {
                match r.bytes() {
                    Ok(body)=>{
                        count+=1;
                        for b in body {hash=hash.wrapping_mul(65599).wrapping_add(u64::from(*b));}
                    }
                    Err(DecodeError::End{at})=>{status=2;error=base+at as u64;break;}
                    Err(DecodeError::Invalid{at,..})=>{status=3;error=base+at as u64;break;}
                    _=>unreachable!(),
                }
            }
            for v in [status,error,count,base+r.position() as u64,hash] {println!("{v}");}
        }
    }
}
