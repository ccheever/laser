let mut state=1771u32;
for initial in [i32::MIN,-1,0,1,i32::MAX] {
    let mut p=Prepared::prepare(&Items::plain("aa bb"), &[TextStyle::default()],
        Settings::default(), &mut DeterministicShaper::default(), None).unwrap();
    p.settings.width=LayoutUnit::from_raw(initial);
    for _ in 0..32 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let filter=[BreakFilter::Layout,BreakFilter::MaxContent,BreakFilter::MinContent][(state%3) as usize];
        let before=p.offer();
        p.set_filter(filter);
        let after=p.offer();
        emit(&[0,before.width.raw() as u32,filter as u32,after.width.raw() as u32]);
    }
}
for byte in [0,1,0xfffffffe,0xffffffff,0x100000000,usize::MAX] {
    let result=std::panic::catch_unwind(||BreakPoint::new(byte,BreakKind::Soft).byte()).unwrap_or(0x100000000);
    emit(&[1,byte as u32,(byte>>32) as u32,result as u32,(result>>32) as u32]);
}
let mut direction=Direction::Ltr;
let mut count=0;
for line in include_str!("../../tests/breaks.txt").lines() {
    if let Some(header)=line.strip_prefix("@ ") {
        direction=if header.split(' ').nth(2)==Some("rtl") {Direction::Rtl} else {Direction::Ltr};
    } else if !(line.is_empty() || line.starts_with('#') || line.starts_with('=')) {
        let styles=[TextStyle{font:FontStyle{size:17.,..Default::default()},..Default::default()}];
        let settings=Settings{width:LayoutUnit::from_raw(320*64),direction,..Default::default()};
        let p=Prepared::new(&Items::plain(line),&styles,settings,&mut DeterministicShaper::default()).unwrap();
        let offer=p.offer();
        emit(&[2,p.settings.width.raw() as u32,p.settings.indent.raw() as u32,p.filter as u32,
            offer.width.raw() as u32,offer.indent.raw() as u32,offer.filter as u32,
            p.default_base as u32,p.base_at(0) as u32,p.estimated_bytes() as u32,
            p.plain_prefix_header as u32,p.all_breaks_prefix_exact as u32,p.soft_breaks_prefix_exact as u32]);
        count+=1;
    }
}
assert_eq!(count,271);
for mode in [WhiteSpace::Normal,WhiteSpace::PreWrap,WhiteSpace::BreakSpaces] {
    for text in ["ab  cd \n", "x  אב", "a\tb", "العربية", "a\u{ad}  b"] {
        let p=Prepared::prepare(&Items::plain(text),&[TextStyle{white_space:mode,..Default::default()}],
            Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
        let mut last=0;
        for (i,c) in p.flow.cells.iter().enumerate() {
            let prev=i.saturating_sub(1);
            let same=|x:usize|p.flow.style(x)==p.flow.style(i);
            let adjacent=last>0 && last==i;
            let op=match p.break_space_items().iter().find(|r|r.contains(&i)) {
                Some(r)=>{last=i+1; if r.start==i {1} else {2}},
                None=>0,
            };
            let flags=[c.is_text(),mode==WhiteSpace::BreakSpaces,c.is_forced_break(),adjacent,
                p.flow.cells[prev].is_text(),same(prev),p.bidi.level(prev)==p.bidi.level(i),
                p.flow.cells[prev].ch()==' ',p.flow.same_text_item(prev,i)];
            let mask=flags.iter().enumerate().fold(0,|m,(i,b)|m|((*b as u32)<<i));
            emit(&[3,mask,op]);
        }
        for byte in 0..=p.flow.text.len() {
            let run=p.runs.get(p.runs.partition_point(|r|r.run.bytes.end<=byte));
            for joining in [Joining::VirtualJoiner,Joining::WholeRun] {
                let bp=BreakPoint::new(byte,BreakKind::Soft);
                emit(&[4,(joining==Joining::WholeRun) as u32,p.has_joining_runs as u32,
                    run.is_some_and(|r|shaping::joining_run(&r.run)) as u32,byte as u32,
                    run.map_or(0,|r|r.run.bytes.start as u32),run.map_or(0,|r|r.cluster_start(byte) as u32),
                    p.allowed_with(&bp,joining) as u32]);
            }
        }
    }
}
for before in [' ','\t','a'] {
    for after in [' ','\t','b','\n'] {
        for mask in 0..16 {
            let mut items=Items::plain(&format!("a{before}"));
            items.push(ItemKind::AtomicInline{node:NodeKey::default(),width:LayoutUnit::ZERO,
                height:LayoutUnit::ZERO,baseline:LayoutUnit::ZERO,vertical_align:VerticalAlign::Baseline,
                out_of_flow:mask&1!=0},2..2,0);
            items.push_text(&after.to_string(),2,0);
            let mode=if mask&2!=0 {WhiteSpace::PreWrap} else {WhiteSpace::Pre};
            let mut p=Prepared::prepare(&items,&[TextStyle{white_space:mode,..Default::default()}],
                Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
            let core=std::rc::Rc::get_mut(&mut p.core).unwrap();
            core.bidi.levels=vec![Some((mask>>2)&1),Some(0),Some(0),Some(0)];
            core.itemization.contexts=vec![None,None,Some((mask>>3) as usize).filter(|x|*x!=0),None];
            let next=core.flow.cells[3];
            let word=core.trim_end_at(2);
            emit(&[5,mask as u32,core.flow.cells[1].ch() as u32,whitespace::phase_two(mode) as u32,
                  next.ch() as u32,next.is_forced_break() as u32,(word>0 && word<2) as u32,
                  core.after_hanging_space_with(2,&Settings::default()) as u32]);
        }
    }
}
