use std::{future::Future,pin::pin,task::{Context,Poll,Waker}};
let mut cases=Vec::new();
for line_break in [LineBreak::Auto,LineBreak::Loose,LineBreak::Normal,LineBreak::Strict,LineBreak::Anywhere] {
    for word_break in [WordBreak::Normal,WordBreak::BreakAll,WordBreak::KeepAll,WordBreak::BreakWord] {
        let config=CssLineBreakConfig{line_break,word_break,overflow_wrap:OverflowWrap::Anywhere,..Default::default()};
        for s in ["ก้ข 👩‍💻🇦🇧","あぁ","\r\nA/1 漢-2א\u{ad}\u{ad}\t","ภาษาไทย","\u{301}e\u{301}",""]{
            cases.push((s.to_string(),config,s.char_indices().map(|p|p.0).collect::<Vec<_>>()));
        }
    }
}
for marked in TE_MARKED {
    let s:String=marked.chars().filter(|c|!matches!(c,'|'|'/')).collect();
    cases.push((s,Default::default(),vec![]));
}
for n in [255,256,257,514]{
    cases.push(("a".repeat(n),Default::default(),vec![]));
}
let mut rng=431u32;
let alphabet:Vec<_>="a1\u{ad}אกข \t\r\n漢ぁ👩\u{200d}…〜!\u{301}".chars().collect();
for n in 0..42{
    let s=(0..n).map(|_|{rng=rng.wrapping_mul(1664525).wrapping_add(1013904223);alphabet[rng as usize%alphabet.len()]}).collect();
    cases.push((s,Default::default(),vec![6,3,12]));
}
for (i,(text,config,words)) in cases.into_iter().enumerate(){
    let boundaries=grapheme::boundaries(&text);
    let mut work=crate::work::Work::default();
    work.can_wait_for_shaping=true;
    let start=255-i%13;
    assert!(!work.due_chunk(start));
    let mut pending=0;
    let answer={
        let mut task=pin!(tailored_from(&text,|_|config,&boundaries,&words,Default::default(),&mut work));
        loop{
            if let Poll::Ready(value)=task.as_mut().poll(&mut Context::from_waker(Waker::noop())) {break value}
            pending+=1;
        }
    };
    assert_eq!(answer,tailored(&text,config,&words));
    let mut left=1;
    while !work.due(){left+=1;}
    let mut row=vec![config.white_space as u32,config.line_break as u32,config.word_break as u32,config.overflow_wrap as u32,
        start as u32,pending,256-left,core::mem::size_of::<CssBreak>().div_ceil(16) as u32,
        words.len() as u32,boundaries.len() as u32,answer.len() as u32,text.len() as u32,
        text.chars().any(|c|line_break_class(c)==SA)as u32];
    row.extend(words.iter().chain(&boundaries).map(|&x|x as u32));
    for b in answer{
        row.extend([b.byte as u32,b.kind as u32]);
        row.extend(pack(b.state));
        row.extend(pack(b.after_lookahead));
    }
    for bytes in text.as_bytes().chunks(4){
        let mut b=[0;4];
        b[..bytes.len()].copy_from_slice(bytes);
        row.push(u32::from_le_bytes(b));
    }
    emit(&row);
}
