// Derive the three independent tables from the exact workspace ICU build.
use icu_normalizer::{properties::CanonicalCombiningClassMapBorrowed,DecomposingNormalizerBorrowed};
use icu_casemap::CaseMapper;
fn table(name:&str, bytes:Vec<u8>) {
    print!("const WEB_OUTPUT_{name}: Slice[u8]=b\"");
    for v in bytes { print!("\\x{v:02x}"); }
    println!("\"");
}
fn main() {
    let n=DecomposingNormalizerBorrowed::new_nfd();
    let f=CaseMapper::new();
    let c=CanonicalCombiningClassMapBorrowed::new();
    let mut data=Vec::new();
    let mut index=Vec::new();
    for x in (0..=0x10ffff).filter_map(char::from_u32) {
        let text=x.to_string();
        let nfd=n.normalize(&text);
        let fold=f.fold_string(&text);
        let class=c.get_u8(x);
        let mut slots=[0u32;2];
        for (i,s) in [nfd.as_ref(),fold.as_ref()].into_iter().enumerate() {
            if s!=text && !(i==0 && ('\u{ac00}'..='\u{d7a3}').contains(&x)) {
                slots[i]=((data.len() as u32)<<8)|(s.chars().count() as u32);
                for value in s.chars() {data.extend((value as u32).to_le_bytes());}
            }
        }
        if slots!=[0,0] || class!=0 {
            for word in [x as u32, class.into(),slots[0],slots[1]] {index.extend(word.to_le_bytes());}
        }
    }
    table("INDEX",index);
    table("SCALARS",data);
}
