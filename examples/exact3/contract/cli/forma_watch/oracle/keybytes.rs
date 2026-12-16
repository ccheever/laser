mod fw { include!("abi/watch.rs"); }
include!("adapter.rs");
fn main(){
    let limit:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let names=Names::new(std::iter::empty());
    let mut value=Fields::default();
    let mut count=0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32).take(limit) {
        value.text.clear();
        value.rows.clear();
        let mut tmp=[0;4];
        let input=ch.encode_utf8(&mut tmp);
        value.add(2,input);
        assert_eq!(value.write(&names),format!("token {input:?}"),"U+{:04x}",ch as u32);
        count+=1;
    }
    eprintln!("compared {count} Unicode scalars");
}
