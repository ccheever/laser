// ABI stress with whole, truncated and invalid UTF-8 operands. The Rust
// framing comes from the two unmodified helper functions next to this file.
mod k {
    include!(env!("BINDINGS"));
}
include!(env!("CONCAT"));

fn main() {
    let mut seed=0x11770009u32;
    let mut out=[0u8;320];
    let mut buf=[0u8;128];
    let mut valid=0;
    let mut invalid=0;
    for i in 0..1_200_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let len=(seed as usize>>16)%129;
        let mut n=0;
        while n<len {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let part=match (seed>>16)%10 {
                0=>"🙂",1=>"é",2=>"\0",3=>"$concat(",4=>"),",5=>"\n",6=>"\u{2028}",7=>"'",
                8=>"s0",_=>"arg[42]",
            };
            if n+part.len()>len {break;}
            buf[n..n+part.len()].copy_from_slice(part.as_bytes());
            n+=part.len();
        }
        let mut right=&buf[..n];
        let mut left=b"x".as_slice();
        if i%12==0 {right=&[0xf0,0x80];}
        if i%2==0 {std::mem::swap(&mut right,&mut left);}
        let cap=if i%3==0 {(seed as usize)%180} else {320};
        let strings=std::str::from_utf8(left).ok().zip(std::str::from_utf8(right).ok());
        if strings.is_some(){valid+=1;}else{invalid+=1;}
        for checked in [false,true] {
            let actual=if checked {
                k::web_checked_concat(left,right,&mut out[..cap]).unwrap()
            } else {
                k::web_concat_fits(left,right,&mut out[..cap]).unwrap()
            };
            if let Some((a,b))=strings {
                let answer=if checked {checked_concat(a,b)} else {concat_fits(a,b)};
                if answer.len()>cap {
                    assert_eq!(actual,-1,"{i} {a:?} {b:?}");
                } else {
                    assert_eq!(actual,answer.len() as i64,"{i} {a:?} {b:?}");
                    assert_eq!(&out[..actual as usize],answer.as_bytes(),"{i} {a:?} {b:?}");
                }
            } else {
                assert_eq!(actual,-2,"{i} {left:?} {right:?}");
            }
        }
    }
    println!("{valid} {invalid}");
}
