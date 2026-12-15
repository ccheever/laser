include!(concat!(env!("S"),"/rd/reader.rs"));
use std::io::{Read,BufReader};
fn word(r:&mut impl Read)->u32 {
    let mut b=[0;4]; r.read_exact(&mut b).unwrap(); u32::from_le_bytes(b)
}
fn main(){
    let f=std::fs::File::open(std::env::args().nth(1).unwrap()).unwrap();
    let mut r=BufReader::new(f);
    let mut count=0;
    while !std::io::BufRead::fill_buf(&mut r).unwrap().is_empty() {
        let n=word(&mut r);
        let length=word(&mut r);
        let code=word(&mut r);
        let size=word(&mut r);
        let dir:Vec<_>=(0..n).map(|_|word(&mut r)).collect();
        let mut input=vec![0;length as usize];
        r.read_exact(&mut input).unwrap();
        let mut expected=vec![0x77;size as usize+1];
        r.read_exact(&mut expected[..size as usize]).unwrap();
        let mut output=vec![0x77;expected.len()];
        assert_eq!(sr_read(&input,&dir,&mut output),Ok(code),"case {count}");
        assert!(expected==output,"case {count} had different bytes");
        if code==1 {
            assert_eq!(sr_read(&input,&dir,&mut output[..size as usize-1]),Ok(21));
            assert!(expected==output);
        }
        count+=1;
    }
    println!("{count} numbered vectors matched");
}
