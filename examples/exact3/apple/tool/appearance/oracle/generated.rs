mod k { include!("abi/appearance.rs"); }
include!("contract.rs");

fn main() {
    let mut s=0xada22u32;
    let mut counts=[0u32;3];
    for i in 0..1_000_000 {
        let mut input=Vec::new();
        for _ in 0..(i%5) {
            s=s.wrapping_mul(1664525).wrapping_add(1013904223);
            let word=NEEDLES[(s as usize>>16)%NEEDLES.len()].as_bytes();
            input.extend_from_slice(if s&1==1 {word} else {&word[..(s as usize>>8)%word.len()]});
            input.push((s>>24) as u8);
        }
        if i%127==0 { input=NEEDLES[..12].join("\n").into_bytes(); }
        let expected=violations_of_source(&input);
        assert_eq!(k::at_appearance_contract(&input).unwrap(), expected,"{i}: {input:?}");
        counts[if expected==8192 {2} else if expected==0 {0} else {1}]+=1;
    }
    assert!(counts.iter().all(|n| *n>0));
    println!("{counts:?}");
}
