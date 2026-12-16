    // A real pending measurement and an illegal crossing in a multi-line paragraph.
    struct Search { ends: Vec<usize>, at: usize }
    impl BalanceSearch for Search {
        fn poll(&mut self, budget: &mut Budget,
                measure: &mut dyn FnMut(usize,usize,&mut Budget)->Poll<f64>) -> Poll<Vec<usize>> {
            while self.at<=self.ends.len() {
                let (i,j)=if self.at==self.ends.len() { (0,*self.ends.last().unwrap()) }
                    else { (self.at.checked_sub(1).map_or(0,|i| self.ends[i]),self.ends[self.at]) };
                let Poll::Ready(used)=measure(i,j,budget) else { return Poll::Pending };
                if self.at==self.ends.len() { assert!(used.is_infinite()); }
                else { assert!(used.is_finite()); }
                self.at+=1;
            }
            Poll::Ready(self.ends.clone())
        }
    }
    for max_lines in [0,1,2,999] {
        let mut host=DeterministicShaper { em:1. };
        let text="a b c\nd e f\n".repeat(36);
        let p=Prepared::new(&Items::plain(&text), &[TextStyle {
            white_space:WhiteSpace::PreLine,..Default::default()
        }],Settings { width:LayoutUnit::from_raw(256), indent:LayoutUnit::from_raw(32),
            ..Default::default() }, &mut host).unwrap();
        let policy=BalancePolicy { max_lines,select:|_,ends,_,_| Box::new(Search { ends:ends.to_vec(), at:0 }) };
        let mut job=BalancedLines::default();
        for i in 0..100000 {
            let mut budget=Budget::new((i%3) as u32);
            let reply=job.next(&p,&mut host,policy,&mut budget);
            emit(&[budget.spent,budget.remaining]);
            match reply {
                Poll::Pending=>emit(&[0]),
                Poll::Ready(None)=>{ emit(&[1]); break; },
                Poll::Ready(Some(l))=>emit(&[2,l.bytes.start as u32,l.bytes.end as u32,
                    l.block.raw()as u32,l.used.raw()as u32,l.height.raw()as u32]),
            }
            assert!(i<99999);
        }
    }
    // A collapsed space crossing two source fragments has independent endpoints.
    let mut segments=Items::default();
    segments.push_text("a ",99,0);
    segments.push_text(" b",2,0);
    let mut host=DeterministicShaper{em:1.};
    let p=Prepared::new(&segments,&[TextStyle::default()],Settings::default(),&mut host).unwrap();
    let mapped=p.flow.source(1);
    assert_eq!((mapped.start,mapped.end),(100,3));
    emit(&[p.min_content_width(&mut host).raw() as u32,p.max_content_width(&mut host).raw() as u32]);
