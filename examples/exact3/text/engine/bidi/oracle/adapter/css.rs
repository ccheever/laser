        let after=text[byte..].chars().next();
        let right=tokens.get(i).filter(|&&(pos,_)|pos==byte).map(|p|p.1);
        let uax=right.is_some_and(|t|state.allows(t,tokens.get(i+1).map(|p|p.1),tokens.get(i+2).map(|p|p.1)));
        let kind=match engine_k::te_css_decide(&[
            before as u32,after.map_or(u32::MAX,|c|c as u32),
            text[..byte-before.len_utf8()].chars().next_back().map_or(u32::MAX,|c|c as u32),
            state.before.map_or(u32::MAX,|t|t.ch as u32),state.last.map_or(u32::MAX,|t|t.class as u32),
            right.map_or(u32::MAX,|t|t.class as u32),uax as u32,words.binary_search(&byte).is_ok() as u32,
            config.white_space as u32,config.line_break as u32,config.word_break as u32,config.overflow_wrap as u32
        ]).unwrap(){
            0=>BreakKind::Soft,1=>BreakKind::Forced,2=>BreakKind::Emergency,3=>BreakKind::End,
            4=>continue,_=>panic!("invalid break packet"),
        };
