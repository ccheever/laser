#[derive(Default)]
pub struct BalancedLines {
    state: engine_k::TeSelectionBalance,
    greedy_job: LineJob,
    greedy: Option<LineBatch>,
    book: Option<Selection>,
    search: Option<Box<dyn BalanceSearch>>,
    paint: Option<PaintJob>,

}

impl BalancedLines {
    pub fn next(
        &mut self, p: &Prepared, shaper: &mut dyn Shaper,
        policy: BalancePolicy, budget: &mut Budget,
    ) -> Poll<Option<Line>> {
        use engine_k as k;
        let book = self.book.get_or_insert_with(selection_open);
        fn point(book: &mut Selection, index:usize)->BreakPoint {
            let mut row=[0;3];
            assert!(book.read(0,index.try_into().unwrap(),&mut row).unwrap());
            let kind=[BreakKind::Soft,BreakKind::Forced,BreakKind::Emergency,BreakKind::End][row[1] as usize];
            BreakPoint::new(row[0] as usize,kind)
        }
        let synchronous = self.greedy_job.synchronous;
        let step = |state: &mut k::TeSelectionBalance, event, end, height| {
            k::te_balanced_lines_next(state, event, u32::try_from(policy.max_lines).unwrap_or(u32::MAX),
                p.breaks.len().try_into().unwrap(), end, height).unwrap()
        };
        let mut action = step(&mut self.state, 0, 0, 0);
        loop {
            match action {
                1 => {
                    let event = match self.greedy_job.next(p, shaper, None, budget) {
                        Poll::Pending => return Poll::Pending,
                        Poll::Ready(Some(line)) => {
                            assert!(book.line(0,line.bytes.end.try_into().unwrap()).unwrap());
                            self.greedy.get_or_insert_with(LineBatch::new).push(line);
                            1
                        }
                        Poll::Ready(None) => 2,
                    };
                    action = step(&mut self.state, event, 0, 0);
                    continue;
                }
                2 => (),
                11 => return Poll::Ready(Some(self.greedy.as_mut().unwrap().pop().unwrap())),
                3 => return self.greedy_job.next(p, shaper, None, budget),
                4 => {
                    if !budget.charge(1) { return Poll::Pending; }
                    action = step(&mut self.state, 3, 0, 0);
                    continue;
                }
                5 => {

                    for &raw in &p.breaks[self.state.read as usize..self.state.limit as usize] {
                        let Some(b) = p.filter_break(raw, p.filter) else { continue; };
                        let byte = b.byte().try_into().unwrap();
                        assert!(book.candidate(0,byte,b.kind as u32,p.allowed(&b)).unwrap());
                    }
                }
                6 => {
                    let search = self.search.get_or_insert_with(|| {
                        let ends: Vec<_> = (0..self.state.greedy).map(|i| {
                            let idx = book.endpoint(0,i).unwrap();
                            assert_ne!(idx, 0);
                            idx as usize
                        }).collect();
                        (policy.select)(book.count(0).unwrap() as usize+1, &ends, p.settings.width, policy.max_lines)
                    });
                    let result = search.poll(budget, &mut |i,j,budget| {
                        let before=book.prefix(0,selection_index(i)).unwrap();
                        let after=book.prefix(0,selection_index(j-1)).unwrap();
                        let pair = |book: &mut Selection, state: &mut k::TeSelectionBalance, ready| {
                            let left=i.try_into().unwrap();
                            let right=j.try_into().unwrap();
                            let action=book.measure(0,left,right,ready).unwrap();
                            // The portable driver must agree before consuming a
                            // release from the native candidate table.
                            assert_eq!(action,k::te_selection_pair(state,left,right,before,after,ready).unwrap());
                            action
                        };
                        match pair(book,&mut self.state, false) {
                            2 => return Poll::Ready(f64::INFINITY),
                            1 => (),
                            _ => panic!("invalid balance measurement"),
                        }
                        let indent = k::te_selection_indent(selection_index(i),p.settings.indent.raw()).unwrap();
                        let job = self.paint.get_or_insert_with(|| {
                            let start = i.checked_sub(1).map_or(0,|n| p.flow.index(point(book,n+1).byte()));
                            let mut job = PaintJob::new(p.as_ref(),start,point(book,j),
                                LayoutUnit::ZERO,indent,0.);
                            job.synchronous = synchronous;
                            job
                        });
                        let Poll::Ready((_,used)) = job.poll(p.as_ref(),shaper,budget) else {
                            return Poll::Pending;
                        };
                        assert_eq!(pair(book,&mut self.state,true),1);
                        self.paint = None;
                        Poll::Ready(k::te_selection_total(indent,used).unwrap())
                    });
                    let Poll::Ready(chosen) = result else { return Poll::Pending; };
                    let ids: Vec<_> = chosen.iter().map(|&n| n as u64).collect();
                    assert!(k::te_balanced(&ids,self.state.greedy.into(),book.count(0).unwrap() as u64).unwrap(),
                            "invalid balanced line selection");
                    self.search = None;
                    self.greedy=None;
                    for index in chosen { assert!(book.select(0,index.try_into().unwrap()).unwrap()); }
                    assert!(book.valid(0).unwrap());
                    action = step(&mut self.state,4,0,0);
                    continue;
                }
                7 => {
                    let index=book.output(0,self.state.output).unwrap();
                    let b=point(book,index as usize);
                    let job = self.paint.get_or_insert_with(|| {
                        let indent = k::te_selection_indent(self.state.start,p.settings.indent.raw()).unwrap();
                        let mut job = PaintJob::new(p.as_ref(),self.state.start as usize,b,
                            LayoutUnit::from_raw(self.state.block),indent,
                            k::te_selection_band(0,p.settings.width.raw(),p.settings.width.raw(),indent,
                                false,false,false,false).unwrap().width);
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
