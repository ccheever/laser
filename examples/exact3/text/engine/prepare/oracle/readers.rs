for white_space in [WhiteSpace::Normal,WhiteSpace::PreWrap,WhiteSpace::BreakSpaces] {
    for s in ["","a","a b", "ab\u{ad}  cd\u{ad}", "א abc אב", "ab\u{ad}  x\u{ad}   c\u{ad}"] {
        let p=Prepared::prepare(&Items::plain(s),&[TextStyle{white_space,..Default::default()}],Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
        let count=p.flow.cells.len();
        let hs=p.spaced_hyphens();
        for end in 0..=count {
            for start in [0,end/2,end] {
                let wanted=p.spaced_hyphen(start,end).map_or(hs.len(),|h|hs.iter().position(|x|core::ptr::eq(x,h)).unwrap());
                let mut row=vec![0,hs.len() as u32,end as u32,start as u32,count as u32,wanted as u32];
                for h in hs {row.extend([h.end as u32,h.cell as u32]);}
                emit(&row);
            }
        }
        for byte in 0..=p.flow.text.len()+1 {
            let expected=p.runs.partition_point(|r|r.run.bytes.end<=byte);
            let mut row=vec![1,p.runs.len() as u32,byte as u32,0,0,expected as u32];
            for c in p.runs.iter(){row.extend([c.run.bytes.end as u32,0]);}
            emit(&row);
        }
    }
}
for policy in 0..4 {
    let style=TextStyle{
        overflow_wrap:if policy&1>0 {OverflowWrap::Anywhere} else {OverflowWrap::Normal},
        word_break:if policy&2>0 {WordBreak::BreakWord} else {WordBreak::Normal},
        ..Default::default()
    };
    let mut p=Prepared::prepare(&Items::plain("abcdef"),&[style],Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
    let core=std::rc::Rc::get_mut(&mut p.core).unwrap();
    for f in [BreakFilter::Layout,BreakFilter::MinContent,BreakFilter::MaxContent] {
        for a in [BreakKind::Soft,BreakKind::Forced,BreakKind::Emergency,BreakKind::End] {
            for b in [BreakKind::Soft,BreakKind::Forced,BreakKind::Emergency,BreakKind::End] {
                core.breaks=vec![BreakPoint::new(1,a),BreakPoint::new(2,b)];
                emit(&[2,policy,f as u32,a as u32,b as u32,core.next_filtered_break(0,f) as u32]);
            }
        }
    }
}
