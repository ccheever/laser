for mode in 0..6 {
    let white_space=[WhiteSpace::Normal,WhiteSpace::PreWrap,WhiteSpace::BreakSpaces][mode%3];
    let mut items=Items::plain("  A\u{ad} א\t ");
    let mut at="  A\u{ad} א\t ".len();
    for j in 0..12 {
        if mode%2==0 || j%3==0 {
            items.push(ItemKind::AtomicInline{node:NodeKey{index:j,generation:0},width:LayoutUnit::ZERO,
                height:LayoutUnit::ZERO,baseline:LayoutUnit::ZERO,vertical_align:VerticalAlign::Baseline,
                out_of_flow:true},at..at+1,0);
            at+=1;
        }
        let text=[" ","\u{ad}","ב \t","a "][j as usize%4];
        items.push_text(text,at,0);
        at+=text.len();
    }
    let prepared=Prepared::prepare(&items,&[TextStyle{white_space,..Default::default()}],
        Settings{direction:if mode<3{Direction::Ltr}else{Direction::Rtl},..Default::default()},
        &mut DeterministicShaper::default(),None).unwrap();
    let p=prepared.as_ref();
    for i in (mode..n).step_by(6) {
        let end=draw() as usize%(p.flow.cells.len()+1);
        let start=draw() as usize%(end+1);
        let b=BreakPoint::new(p.flow.byte(end),BreakKind::Soft);
        let mut j=PaintJob::new(p,start,b,LayoutUnit::ZERO,0.,100.);
        let mut s=k::te_end_open(start as u32,j.first as u32,j.fit_end as u32,end as u32,
            p.flow.has_place,p.flow.has_paint_positions,p.settings.applies(PlaceRule::SoftHyphen),end==p.flow.cells.len()).unwrap();
        let mut reads=[0usize;3];
        while s.phase!=3 {
            let ix=k::te_end_read(&s).unwrap();
            let row=if ix==0{k::TeFlowSlot::default()}else{p.flow.cells[ix as usize-1].te_test_slot(ix-1)};
            let q=k::te_end_trim(&s,row).unwrap();
            let trimmed=if q>0{p.trim_end_at(q as usize) as u32}else{0};
            let cost=k::te_end_tick(&mut s,row,trimmed).unwrap();
            assert!(cost>=0);
            if cost>0 {
                reads[cost as usize-1]+=1;
                assert!(j.find_ends(p));
                assert_eq!(reads,j.end_reads);
            }
        }
        assert!(!j.find_ends(p));
        let cp=|at:usize|p.flow.cells.get(at).map_or(0,|c|c.ch()as u32);
        let skip=k::te_end_finish(&s,p.base_at(start) as u32,white_space==WhiteSpace::BreakSpaces,
            cp(j.first),cp((s.fit as usize).wrapping_sub(1))).unwrap();
        assert_eq!((s.fit,s.places,s.space!=0,s.hyphen,skip),(j.fit_end as u32,j.places as u32,j.space,
            j.hyphen_end.map_or(0,|b|p.flow.index(b) as u32),j.skipped_space as u32),"ends {i} {start}..{end}");
        done+=1;
    }
}
