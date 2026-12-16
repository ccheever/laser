for word_break in [WordBreak::Normal,WordBreak::BreakWord] {
    for overflow_wrap in [OverflowWrap::Normal,OverflowWrap::Anywhere] {
        for text in ["","a","ab cd","a\nb\tc","abcde\u{ad}","אב cd", "保存"] {
            let style=TextStyle{word_break,overflow_wrap,white_space:WhiteSpace::PreWrap,..Default::default()};
            let items=Items::plain(text);
            let mut shaper=DeterministicShaper::default();
            for editable in [false,true] {
                let build=if editable {Prepared::prepare_editable} else {Prepared::prepare};
                let p=build(&items,&[style.clone()],Settings::default(),&mut shaper,None).unwrap();
                let mut row=vec![editable as u32,p.breaks.len() as u32,
                    p.edit.as_ref().map_or(0,|e|e.break_states.len()as u32)];
                for (i,b) in p.breaks.iter().enumerate() {
                    let policy=(overflow_wrap==OverflowWrap::Anywhere)as u32 + 2*(word_break==WordBreak::BreakWord)as u32;
                    row.extend([b.byte,b.kind as u32,policy]);
                    for filter in [BreakFilter::Layout,BreakFilter::MaxContent,BreakFilter::MinContent] {
                        row.push(p.next_filtered_break(i,filter) as u32);
                    }
                }
                emit(&row);
            }
        }
    }
}
