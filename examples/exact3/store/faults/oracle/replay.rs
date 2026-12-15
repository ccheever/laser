include!(concat!(env!("S"),"/faults/faults.rs"));
fn pop(bytes:&mut &[u8])->Vec<u8>{
    let len=u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    let v=bytes[4..4+len].to_vec();
    *bytes=&bytes[4+len..];
    v
}
fn main(){
    let data=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut bytes=data.as_slice();
    let mut count=0;
    while !bytes.is_empty(){
        let input=pop(&mut bytes);
        let mut want=pop(&mut bytes);
        let size=u32::try_from(want.len()).unwrap();
        want.push(0xdd);
        let mut dst=vec![0xdd;want.len()];
        let n=sf_session(&input,&mut dst);
        let diff=dst.iter().zip(&want).position(|(x,y)|x!=y);
        if n!=Ok(size)||diff.is_some(){
            let i=diff.unwrap_or(0);
            let end=(i+24).min(dst.len());
            panic!("trace {count}, length {n:?} want {size}, byte {i} got {:?}, want {:?}",&dst[i..end],&want[i..end]);
        }
        count+=1;
    }
    println!("{count} disk traces matched");
}
