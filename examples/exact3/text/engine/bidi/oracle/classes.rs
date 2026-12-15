for c in [AL,AN,B,BN,CS,EN,ES,ET,FSI,L,LRE,LRI,LRO,NSM,ON,PDF,PDI,R,RLE,RLI,RLO,S,WS] {
    emit(&[0,c as u32,isolate(c) as u32,removed(c) as u32]);
}
for l in 0..=125 {
    for c in [R,L,AN,EN,ON] {
        // An isolated character at each paragraph parity gives the implicit delta.
        let ch=match c {R=>"א", L=>"a", AN=>"١", EN=>"1", _=>"!"};
        let p=resolve(ch,Some(l%2));
        emit(&[1,l as u32,direction(l) as u32,p.classes[0] as u32,(p.levels[0].unwrap()-p.base) as u32]);
    }
}
for ch in ['\u{2329}','\u{232a}','a','〈','〉'] {emit(&[2,ch as u32,canonical(ch) as u32]);}
for m in [UnicodeBidi::Normal,UnicodeBidi::Embed,UnicodeBidi::Isolate,UnicodeBidi::BidiOverride,UnicodeBidi::IsolateOverride,UnicodeBidi::Plaintext] {
    for d in [Direction::Ltr,Direction::Rtl] {
        let (a,b)=controls(m,d);
        let pack=|s:&str|s.chars().rev().fold(0u32,|v,c|(v<<16)|c as u32);
        emit(&[3,m as u32,d as u32,pack(a),pack(b)]);
    }
}
let a=Checkpoint{byte:1,base:0,strong:R,level:4,resolved:L};
for i in 0..5 {
    let mut b=a.clone();
    match i {0=>b.byte=2,1=>b.base=1,2=>b.strong=L,3=>b.level=5,_=>b.resolved=AN}
    emit(&[4,a.base as u32,a.strong as u32,a.level as u32,a.resolved as u32,b.base as u32,b.strong as u32,b.level as u32,b.resolved as u32,a.compatible(&b) as u32]);
}
