mod k { include!("guardabi/readers.rs"); }
fn main() {
    let buf=std::fs::read("readers.bin").unwrap();
    let mut bytes=buf.as_slice();
    let mut total=0;
    while !bytes.is_empty() {
        let mut h=[0;6];
        for word in &mut h {
            *word=u32::from_le_bytes(bytes[..4].try_into().unwrap());
            bytes=&bytes[4..];
        }
        let (rel,tail)=bytes.split_at(h[1] as usize);
        let (text,tail)=tail.split_at(h[2] as usize);
        bytes=tail;
        let mut result=[0;3];
        assert_eq!(k::cli_icon_guard(rel,text,h[0],&mut result).unwrap_or_else(|e|panic!("{total} {} {e:?}",String::from_utf8_lossy(rel))),0);
        assert_eq!(result,h[3..],"reader {} path {}",total,String::from_utf8_lossy(rel));
        total+=1;
    }
    println!("{total} reader inputs matched");
}
