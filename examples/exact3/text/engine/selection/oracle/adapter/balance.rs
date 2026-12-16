#[derive(Default)]
pub struct BalancedLines {
    state: engine_k::TeSelectionBalance,
    greedy_job: LineJob,
    greedy: alloc::collections::VecDeque<Line>,
    ends: Vec<u32>,
    candidates: Vec<BreakPoint>,
    bytes: Vec<u32>,
    forced: Vec<u32>,
    search: Option<Box<dyn BalanceSearch>>,
    paint: Option<PaintJob>,
    output: Vec<usize>,
}

impl BalancedLines {
    pub fn next(
        &mut self, p: &Prepared, shaper: &mut dyn Shaper,
        policy: BalancePolicy, budget: &mut Budget,
    ) -> Poll<Option<Line>> {
        use engine_k as k;
        let synchronous = self.greedy_job.synchronous;
        let step = |state: &mut k::TeSelectionBalance, event, end, height| {
            k::te_balanced_lines_next(state, event, policy.max_lines.min(u32::MAX as usize) as u32,
                p.breaks.len().try_into().unwrap(), end, height).unwrap()
        };
        let mut action = step(&mut self.state, 0, 0, 0);
        loop {
            match action {
                1 => {
                    let event = match self.greedy_job.next(p, shaper, None, budget) {
                        Poll::Pending => return Poll::Pending,
                        Poll::Ready(Some(line)) => {
                            self.ends.push(line.bytes.end.try_into().unwrap());
                            self.greedy.push_back(line);
                            1
                        }
                        Poll::Ready(None) => 2,
                    };
                    action = step(&mut self.state, event, 0, 0);
                    continue;
                }
                2 => self.ends.clear(),
                11 => return Poll::Ready(Some(self.greedy.pop_front().unwrap())),
                3 => return self.greedy_job.next(p, shaper, None, budget),
                4 => {
                    if !budget.charge(1) { return Poll::Pending; }
                    action = step(&mut self.state, 3, 0, 0);
                    continue;
                }
                5 => {
                    if self.forced.is_empty() { self.forced.push(0); }
                    for &raw in &p.breaks[self.state.read as usize..self.state.limit as usize] {
                        let Some(b) = p.filter_break(raw, p.filter) else { continue; };
                        let byte = b.byte().try_into().unwrap();
                        let greedy = k::te_selection_lookup(&self.ends, byte).unwrap();
                        let code = k::te_balance_kind(b.kind as u32, p.allowed(&b), greedy != 0).unwrap();
                        if code != 0 {
                            self.bytes.push(byte);
                            self.candidates.push(b);
                            self.forced.push(self.forced.last().unwrap() + (code - 1));
                        }
                    }
                }
                6 => {
                    let search = self.search.get_or_insert_with(|| {
                        let ends: Vec<_> = self.ends.iter().map(|&b| {
                            let idx = k::te_selection_lookup(&self.bytes, b).unwrap();
                            assert_ne!(idx, 0);
                            idx as usize
                        }).collect();
                        (policy.select)(self.candidates.len()+1, &ends, p.settings.width, policy.max_lines)
                    });
                    let result = search.poll(budget, &mut |i,j,budget| {
                        let pair = |state: &mut k::TeSelectionBalance, ready| {
                            k::te_selection_pair(state, i.try_into().unwrap(), j.try_into().unwrap(),
                                self.forced[i], self.forced[j-1], ready).unwrap()
                        };
                        match pair(&mut self.state, false) {
                            2 => return Poll::Ready(f64::INFINITY),
                            1 => (),
                            _ => panic!("invalid balance measurement"),
                        }
                        let indent = k::te_selection_indent(i as u32,p.settings.indent.raw()).unwrap();
                        let job = self.paint.get_or_insert_with(|| {
                            let start = i.checked_sub(1).map_or(0,|n| p.flow.index(self.bytes[n] as usize));
                            let mut job = PaintJob::new(p.as_ref(),start,self.candidates[j-1],
                                LayoutUnit::ZERO,indent,0.);
                            job.synchronous = synchronous;
                            job
                        });
                        let Poll::Ready((_,used)) = job.poll(p.as_ref(),shaper,budget) else {
                            return Poll::Pending;
                        };
                        assert_eq!(pair(&mut self.state,true),1);
                        self.paint = None;
                        Poll::Ready(indent + used)
                    });
                    let Poll::Ready(chosen) = result else { return Poll::Pending; };
                    let ids: Vec<_> = chosen.iter().map(|&n| n as u64).collect();
                    assert!(k::te_balanced(&ids,self.state.greedy.into(),self.candidates.len() as u64).unwrap(),
                            "invalid balanced line selection");
                    self.search = None;
                    self.greedy.clear();
                    self.output = chosen;
                    action = step(&mut self.state,4,0,0);
                    continue;
                }
                7 => {
                    let b = self.candidates[self.output[self.state.output as usize]-1];
                    let job = self.paint.get_or_insert_with(|| {
                        let indent = k::te_selection_indent(self.state.start,p.settings.indent.raw()).unwrap();
                        let mut job = PaintJob::new(p.as_ref(),self.state.start as usize,b,
                            LayoutUnit::from_raw(self.state.block),indent,p.settings.width.to_f64()-indent);
                        job.synchronous = synchronous;
                        job
                    });
                    let Poll::Ready((line,_)) = job.poll(p.as_ref(),shaper,budget) else {
                        return Poll::Pending;
                    };
                    let end = p.flow.index(b.byte()).try_into().unwrap();
                    assert_eq!(step(&mut self.state,5,end,line.height.raw()),9);
                    self.paint = None;
                    return Poll::Ready(Some(line));
                }
                8 => return Poll::Ready(None),
                _ => unreachable!(),
            }
            action = step(&mut self.state,0,0,0);
        }
    }
}
