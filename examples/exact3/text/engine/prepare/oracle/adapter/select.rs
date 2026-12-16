        let tail = self.breaks.get(idx..).unwrap_or_default();
        for chunk in tail.chunks(16) {
            let mut rows = [engine_k::TeBreakPoint::default(); 16];
            let mut policy = [0u8; 16];
            for (i,b) in chunk.iter().enumerate() {
                rows[i] = engine_k::TeBreakPoint { byte: b.byte, kind: b.kind as u32 };
                if filter == BreakFilter::MinContent && b.kind == BreakKind::Emergency {
                    let end = self.flow.index(b.byte());
                    let style = &self.styles[self.flow.style(end-1)];
                    policy[i] = (style.overflow_wrap == OverflowWrap::Anywhere) as u8
                        | ((style.word_break == WordBreak::BreakWord) as u8) << 1;
                }
            }
            let n = engine_k::te_prepare_select(&rows[..chunk.len()], &policy[..chunk.len()], filter as u32).unwrap();
            assert!(n <= chunk.len() as u64);
            idx += n as usize;
            if n < chunk.len() as u64 { break; }
        }
        idx
