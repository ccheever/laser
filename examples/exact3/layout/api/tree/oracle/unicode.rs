include!("tree.rs");
fn main() {
    let mut total=0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut bytes=[0;4];
        let s=c.encode_utf8(&mut bytes).as_bytes();
        for upper in [false,true] {
            let mut dst=[0;16];
            let n=base_case(s,upper,&mut dst).unwrap();
            let wanted=if upper {c.to_uppercase().collect::<String>()}else{c.to_lowercase().collect()};
            assert_eq!(&dst[..usize::try_from(n).unwrap()],wanted.as_bytes(),"U+{:04X} upper={upper}",u32::from(c));
            total+=1;
        }
    }
    println!("{total}");
}
