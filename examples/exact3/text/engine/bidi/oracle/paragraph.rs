use std::{future::Future,pin::pin,task::{Context,Poll,Waker}};
let mut cases = Vec::new();
for line in include_str!("../tests/ucd/BidiTest.txt").lines() {
    let Some((seq,flags))=line.split('#').next().unwrap().split_once(';') else {continue};
    let mask=flags.trim().parse::<u8>().unwrap();
    let text:String=seq.split_whitespace().map(te_representative).collect();
    for (i,b) in [None,Some(0),Some(1)].into_iter().enumerate() {
        if mask & (1<<i)!=0 {cases.push((text.clone(),b,None,true,false));}
    }
}
for line in include_str!("../tests/ucd/BidiCharacterTest.txt").lines() {
    let mut fields=line.split('#').next().unwrap().split(';');
    let input=fields.next().unwrap();
    let Some(mode)=fields.next() else {continue};
    let b=mode.trim().parse::<u8>().unwrap();
    let text=input.split_whitespace().map(|h|char::from_u32(u32::from_str_radix(h,16).unwrap()).unwrap()).collect();
    cases.push((text,(b<2).then_some(b),None,true,false));
}
assert_eq!(cases.len(),968);
let mut texts:Vec<String>=["","hello world","Order #12345: $99.50 (+12.5% / -3,400.00)",
    "a (b [c {d}]) + 1-2 = -1\tend","(((1 + 2) * (3 - 4)) / 5)","Café résumé naïve 2026-12-07 100%",
    "ا12","(ا","hello אב","price 100 ال","e\u{301}clair","a\u{2067}b\u{2069}c","soft\u{ad}hyphen",
    "a\u{2068}א12\u{2066}x\u{2069}\u{2069}b","א(ב)a","\u{2068}\u{2068}a\u{2069}א\u{2069}","\u{202a}a\u{202c}"]
    .iter().map(|s|s.to_string()).collect();
for n in [62,63,64,66] {texts.push(format!("{}x{}z","(".repeat(n),")".repeat(n)));}
for n in [255,256,257,513] {texts.push("x".repeat(n));}
let mut rng=4711u32;
let alphabet:Vec<_>="אבa١1 $,ٻ\u{2068}\u{2069}\u{2067}\u{202c}\u{202d}\u{202e}\u{301}(\u{2329}〉)".chars().collect();
for n in 1..41 {
    texts.push((0..n).map(|_|{rng=rng.wrapping_mul(1664525).wrapping_add(1013904223);alphabet[rng as usize%alphabet.len()]}).collect());
}
// X5a to X6a. RLE inside an LRI on either side of the depth limit.
for n in [61,62] {
    let nested=format!("{}\u{2066}\u{202b}\u{2069}\u{202c}aא","\u{202a}\u{202b}".repeat(n));
    texts.push(nested);
}
for s in texts {
    for (b,w,c) in [(None,true,false),(Some(0),true,false),(Some(1),true,false),(Some(0),false,true)] {
        cases.push((s.clone(),b,None,w,c));
    }
    if let Some(cp)=resolve(&s,Some(0)).checkpoints.first(){
        cases.push((s[cp.byte..].to_owned(),None,Some(cp.clone()),true,false));
    }
}
for (i,(text,base,seed,want,compact)) in cases.into_iter().enumerate() {
    let mut work=crate::work::Work::default();
    work.can_wait_for_shaping=true;
    let start=255-i%37;
    assert!(!work.due_chunk(start));
    let mut pending=0;
    let mut p={
        let mut task=pin!(resolve_steps(&text,base,seed.as_ref(),want,compact,&mut work));
        loop {
            if let Poll::Ready(v)=task.as_mut().poll(&mut Context::from_waker(Waker::noop())) {break v}
            pending+=1;
        }
    };
    let mut left=1;
    while !work.due(){left+=1;}
    let mut row=vec![seed.as_ref().map(|s|s.base).or(base).unwrap_or(255) as u32,
        seed.as_ref().map_or(255,|c|c.strong as u32),want as u32,compact as u32,start as u32,pending,
        256-left,p.base as u32,p.levels.len() as u32,p.checkpoints.len() as u32,text.len() as u32];
    for k in 0..p.levels.len() {
        row.push(p.original[k] as u32|((p.classes[k] as u32)<<8)|((p.level(k).unwrap_or(255) as u32)<<16));
    }
    for cp in &p.checkpoints {row.extend([cp.byte,cp.base as usize,cp.strong as usize,cp.level as usize,cp.resolved as usize].map(|v|v as u32));}
    let keep=i%2==0;
    let uniform=i%3!=0;
    p.compact(keep,uniform);
    row.extend([keep as u32,uniform as u32,p.original.len() as u32,p.classes.len() as u32,p.checkpoints.len() as u32,p.level(0).unwrap_or(255) as u32]);
    for bytes in text.as_bytes().chunks(4) {
        let mut b=[0;4];
        b[..bytes.len()].copy_from_slice(bytes);
        row.push(u32::from_le_bytes(b));
    }
    emit(&row);
}
