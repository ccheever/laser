// Differential for the text entry used by the style_forms adapter.
use exact_layout::AuthoredPercentage;
fn main() {
    let mut seed=0x923d7a11u32;
    let mut next=|| {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut totals=[0u64;4];
    let mut invalid=0;
    let mut compare=|b:&[u8]| {
        let mut out=[0;3];
        let code=txn_k::la_lengths_parse(b,&mut out).unwrap();
        let Ok(text)=std::str::from_utf8(b) else {
            // FromStr takes a str. Probe the K byte boundary separately.
            assert_eq!(code,2,"invalid UTF-8 {b:?}");
            invalid+=1;
            return;
        };
        let expected=match text.parse::<AuthoredPercentage>() {
            Ok(p)=>{
                assert_eq!(format!("{p:?}"),format!("AuthoredPercentage {{ coeff_lo: {}, coeff_hi: {}, exponent: {} }}",
                    out[0],out[1],i32::from_ne_bytes(out[2].to_ne_bytes())),"{text:?}");
                0
            }
            Err("percentage exponent")=>1,
            Err("percentage number")=>2,
            Err("percentage precision")=>3,
            Err(other)=>panic!("{text:?} {other}"),
        };
        assert_eq!(code,expected,"{text:?}");
        totals[usize::try_from(code).unwrap()]+=1;
    };
    for b in 0..=255 {compare(&[b]);}
    for n in [0,1,18,19,20,255,4096,65536] {
        for digit in ["0","9"] {compare(digit.repeat(n).as_bytes());}
    }
    let signs=["","+","-","++"," "];
    let mantissas=["",".","0","0.00","9223372036854775807","9223372036854775808",
                   "0.00100","1..2","-1","3\n","\u{0}","９"];
    let exponents=["","e","E+0","e-","e2147483647","E2147483648","e-2147483648",
                   "E-2147483649","e0e1","e-00020","%","\r"];
    for i in 0..1_000_000 {
        let sign=signs[(next() as usize)%signs.len()];
        let exp=exponents[(next() as usize)%exponents.len()];
        let s=match i%4 {
            0=>format!("{sign}{}{exp}",mantissas[next() as usize%mantissas.len()]),
            1=>format!("{sign}{}.{:09}{exp}",next(),next()),
            2=>format!("{}.{:06}e{}",next(),next()%1_000_000,next()%500),
            _=>format!("{sign}{}{}{}{exp}",next(),next(),next()),
        };
        compare(s.as_bytes());
    }
    assert!(totals.iter().all(|x|*x!=0));
    println!("{} {} {} {} {}",totals[0],totals[1],totals[2],totals[3],invalid);
}
