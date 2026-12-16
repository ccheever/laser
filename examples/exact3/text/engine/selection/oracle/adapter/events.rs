        loop {
            let candidate = self.candidate(p,shaper,bands,budget);
            let Poll::Ready(Some(line)) = candidate else { return candidate; };
            let mut next = self.start;
            let end=walk::advance_cell(&p.flow,&mut next,line.bytes.end);
            match self.selection_event(p,1,end,bands.is_some(),line.height) {
                4 => continue,
                5 => return Poll::Ready(Some(line)),
                _ => unreachable!(),
            }
        }
    }

    fn selection_event(&mut self,p:PreparedRef<'_>,event:u32,end:usize,bands:bool,height:LayoutUnit)->u32 {
        let mut state=engine_k::TeLineJob {
            start:selection_index(self.start),block:self.block.raw(),continuation:self.continuation as u8,
            break_cursor:selection_index(self.break_cursor),scan:if self.scan.is_some(){0}else{u32::MAX},
            synchronous:self.synchronous as u8,render:if self.render.is_some(){0}else{u32::MAX},
            probe_height:self.probe_height.raw(),
        };
        let action=engine_k::te_line_job_next(&mut state,event,p.flow.cells.len().try_into().unwrap(),
            end.try_into().unwrap(),bands,height.raw()).unwrap();
        self.start=state.start as usize;
        self.block=LayoutUnit::from_raw(state.block);
        self.continuation=state.continuation!=0;
        self.probe_height=LayoutUnit::from_raw(state.probe_height);
        action
    }
