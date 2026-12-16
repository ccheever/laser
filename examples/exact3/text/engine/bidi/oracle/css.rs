for i in 0..24 {
    let config=CssLineBreakConfig{
        white_space:[WhiteSpace::Normal,WhiteSpace::Nowrap,WhiteSpace::Pre,WhiteSpace::PreLine,WhiteSpace::BreakSpaces,WhiteSpace::PreWrap][i%6],
        word_break:[WordBreak::Normal,WordBreak::BreakAll,WordBreak::KeepAll,WordBreak::BreakWord][(i/3)%4],
        line_break:[LineBreak::Auto,LineBreak::Loose,LineBreak::Normal,LineBreak::Strict,LineBreak::Anywhere][i%5],
        overflow_wrap:if i%7==0{OverflowWrap::Anywhere}else{OverflowWrap::Normal},
        ..Default::default()
    };
    for text in [" >!>\">~>\u{7f}>","a bc  d\t-e\nX\r\n", "漢〜字゠あ‐い–々〻ゝゞヽヾ・：；･‼⁇⁈⁉！？… …％", "a/b -> a-2 -1\u{ad}\u{ad}z", "ภาษาไทย","\t-a\t‐a\t-א\t-中\t?a\t)א\t,a\taה x-a x‐a", "אa中1！\n"] {
        let words=[3,6,12];
        let expected=tailored(text,config,&words);
        let ts=crate::work::finish(tokens(text, |_|matches!(config.line_break,LineBreak::Strict|LineBreak::Normal),&mut Default::default()));
        let mut state=BreakState::default();
        let mut k=0;
        for byte in grapheme::boundaries(text).into_iter().filter(|&b|b!=0){
            while k<ts.len() && ts[k].0<byte {state.push(ts[k].1);k+=1;}
            let r=ts.get(k).filter(|p|p.0==byte).map(|p|p.1);
            let allow=r.is_some_and(|t|state.allows(t,ts.get(k+1).map(|p|p.1),ts.get(k+2).map(|p|p.1)));
            let mut left=text[..byte].chars().rev();
            emit(&[left.next().unwrap() as u32,text[byte..].chars().next().map_or(u32::MAX,|c|c as u32),
                left.next().map_or(u32::MAX,|c|c as u32),state.before.map_or(u32::MAX,|t|t.ch as u32),
                state.last.map_or(u32::MAX,|t|t.class as u32),r.map_or(u32::MAX,|t|t.class as u32),
                allow as u32,words.contains(&byte) as u32,config.white_space as u32,config.line_break as u32,
                config.word_break as u32,config.overflow_wrap as u32,
                expected.iter().find(|e|e.byte==byte).map_or(4,|e|e.kind as u32)]);
        }
    }
}
