// Read the two private Rust helpers in the oracle copy. The shipping
// adapter never receives this file.
mod k {include!("abi/emit.rs");}
fn main() {
    let mut seed=191u32;
    let mut next=||{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed>>16
    };
    let alphabet=b"aZ_Az09-$@\x00_ \n\"\\";
    let mut count=0u32;
    let mut dst=[0u8;256];
    for i in 0..1_000_000 {
        let mut bytes=Vec::new();
        if i<KEYWORDS.len() {
            bytes.extend_from_slice(KEYWORDS[i].as_bytes());
        } else if i<KEYWORDS.len()+256 {
            bytes.push((i-KEYWORDS.len()) as u8);
        } else {
            for _ in 0..next()%24 {
                match next()%12 {
                    0=>bytes.push(next() as u8),
                    1=>bytes.extend_from_slice("é".as_bytes()),
                    2=>bytes.extend_from_slice("界".as_bytes()),
                    _=>bytes.push(alphabet[next() as usize%alphabet.len()]),
                }
            }
        }
        for field in [false,true] {
            let n=k::cli_emit_name(&bytes,field,&mut dst).unwrap();
            if let Ok(s)=std::str::from_utf8(&bytes) {
                let expected=if field {field_name(s)}else{type_name(s)};
                assert_eq!(n,expected.len() as i64,"{i} {s:?} field={field}");
                assert_eq!(&dst[..n as usize],expected.as_bytes(),"{i} {s:?} field={field}");
                if i%23==0 {
                    assert_eq!(k::cli_emit_name(&bytes,field,&mut dst[..n as usize-1]).unwrap(),-1);
                }
            }else{
                assert_eq!(n,-2,"{i} {bytes:?}");
            }
        }
        count+=1;
    }
    println!("name pairs {count}");
}
