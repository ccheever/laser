        let mut anywhere=false;
        let mut break_word=false;
        if filter==BreakFilter::MinContent && b.kind==BreakKind::Emergency {
            let end=self.flow.index(b.byte());
            let style=&self.styles[self.flow.style(end-1)];
            anywhere=style.overflow_wrap==OverflowWrap::Anywhere;
            break_word=style.word_break==WordBreak::BreakWord;
        }
        b.kind=match engine_k::te_filter_break(b.kind as u32,filter as u32,anywhere,break_word).unwrap(){
            0=>BreakKind::Soft,1=>BreakKind::Forced,2=>BreakKind::Emergency,3=>BreakKind::End,4=>return None,_=>unreachable!()
        };
        Some(b)
