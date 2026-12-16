
#[cfg(test)]
#[test]
fn te_projection_generated() {
    use engine_k::{TePrepareProjection,te_prepare_span,te_prepare_glyph};
    println!("reader cases {}",te_reader_generated());
    println!("float cases {}",te_float_cases());
    let mut seed=1186004u32;
    let mut draw=|| {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as usize
    };
    let alphabet=['a','\t','\n',' ','é','ش','א','\u{200e}','\u{301}','β','𠮷','🦋','\u{ad}'];
    let mut compared=0;
    for i in 0..4096 {
        let n=if i==0 {1025} else {draw()%48};
        let s:String=(0..n).map(|_|alphabet[draw()%alphabet.len()]).collect();
        let style=TextStyle{white_space:WhiteSpace::Pre,..Default::default()};
        let flow=whitespace::phase_one(&Items::plain(&s),&[style]);
        let bytes=flow.text.as_bytes();
        let mut pen=TePrepareProjection::default();
        let mut widths=vec![0.;flow.cells.len()];
        let mut stock=widths.clone();
        for _ in 0..256 {
            let a=draw()%(bytes.len()+1);
            let b=draw()%(bytes.len()+1);
            let start=a.min(b);
            let end=a.max(b);
            let got=te_prepare_span(&mut pen,bytes,widths.len() as u32,start as u32,end as u32).unwrap();
            let first=flow.index(start);
            let last=flow.index(end);
            assert_eq!((got.start,got.count),(first as u32,(last-first)as u32),"{s:?} {start}..{end}");
            let delta=(draw() as i32) as f64/64.;
            let at=flow.index(a);
            if at<stock.len() { stock[at]+=delta; }
            let ok=te_prepare_glyph(&mut pen,bytes,&mut widths,a as u32,delta).unwrap();
            assert_eq!(ok,at<stock.len(),"{s:?} {a}");
            assert_eq!(widths,stock,"{s:?} {a}");
            compared+=1;
        }
    }
    println!("projections {compared}");
}

fn te_reader_generated() -> usize {
    let mut state=1186005u32;
    let mut draw=|| {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state>>8) as usize
    };
    let mut compared=0;
    for i in 0..4096 {
        let size=1+draw()%9;
        let text="aa\u{ad}   b".repeat(size)+"\u{ad}";
        let style=TextStyle{
            overflow_wrap:if i&1>0 {OverflowWrap::Anywhere} else {OverflowWrap::Normal},
            word_break:if i&2>0 {WordBreak::BreakWord} else {WordBreak::Normal},
            white_space:WhiteSpace::PreWrap,..Default::default()
        };
        let mut p=Prepared::prepare(&Items::plain(&text),&[style],Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
        let c=std::rc::Rc::get_mut(&mut p.core).unwrap();
        let n=c.flow.cells.len();
        assert!(!c.spaced_hyphens().is_empty());
        c.breaks=(1..=n).map(|j|{
            let kind=if i%5==0 {BreakKind::Emergency} else {
                [BreakKind::Emergency,BreakKind::Soft,BreakKind::Forced,BreakKind::End][draw()%4]
            };
            BreakPoint::new(c.flow.byte(j),kind)
        }).collect();
        for k in 0..256 {
            let index=match k {0=>usize::MAX,1=>n,2=>0,_=>draw()%(n+2)};
            let filter=[BreakFilter::Layout,BreakFilter::MaxContent,BreakFilter::MinContent][draw()%3];
            assert_eq!(c.next_filtered_break(index,filter),c.te_pin_next_filtered_break(index,filter),
                "seed 1186005 paragraph {i} draw {k} {index} {filter:?} {:?}",c.breaks);
            let end=draw()%(n+1);
            let start=draw()%(end+1);
            assert_eq!(c.spaced_hyphen(start,end).map(|h|h.cell),c.te_pin_spaced_hyphen(start,end).map(|h|h.cell),
                "seed 1186005 paragraph {i} draw {k} {text:?} {start}..{end}");
            compared+=1;
        }
    }
    compared
}
