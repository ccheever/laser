use native as gn;
use std::collections::BTreeMap;
// ADAPTER

fn main(){
    let dict=["","\0","a","a\0","ab","b","ab","𝄞","🙂","é","e\u{301}","0","zz"];
    let mut x=0xbadc0deu32;
    let mut next=||{x=x.wrapping_mul(1664525).wrapping_add(1013904223);x>>8};
    for case in 0..1_000_000 {
        let n=if case==0 {4096} else {next() as usize%13};
        let mut keys=Vec::new();
        let mut picture=Vec::new();
        for _ in 0..n {
            let a=dict[next()as usize%dict.len()];
            let b=dict[next()as usize%dict.len()];
            keys.push((a,b));
            picture.extend_from_slice(&(next()%(1+(case%16))).rotate_left(case%32).to_le_bytes());
        }
        let (ids,ranks,counts)=grouped(keys.iter().copied());
        let mut expected=BTreeMap::new();
        for (&key,rank) in keys.iter().zip(ranks) {
            let entry=expected.entry(key).or_insert(0u32);
            assert_eq!(*entry,rank,"case {case} {keys:?}");
            *entry+=1;
        }
        let actual=ids.iter().map(|&i|keys[i as usize]).zip(counts);
        assert!(actual.eq(expected),"case {case} {keys:?}");
        let expected=rust_colours(&picture);
        assert!(palette(&picture).eq(expected),"case {case} {picture:?}");
    }
    println!("1000000 pair maps and 1000000 palettes");
}
