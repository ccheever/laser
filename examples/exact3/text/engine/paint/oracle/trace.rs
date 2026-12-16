fn phase(s:&Phase)->u32 {
    match s {
        Phase::Trim=>0,Phase::Slots=>1,Phase::Run=>2,Phase::Shape(_)=>3,Phase::Glyphs(..)=>4,
        Phase::Metrics=>5,Phase::Align=>6,Phase::Width=>7,Phase::Visual(_)=>8,Phase::Observe=>9,
        Phase::ObserveBox{..}=>10,Phase::Attach=>11,Phase::Emit=>12,Phase::EmitBox{..}=>13,
        Phase::EmitPieces=>14,Phase::Cleanup=>15,Phase::EmitGlyphs{..}=>16,
    }
}
for (text,boxed) in [("a",false),("a b",true),("a\tב",true),("X \n",false),("\u{200e}AB",false)] {
    let node=NodeKey{index:0,generation:0};
    let mut items=Items::default();
    if boxed {
        items.push(ItemKind::InlineBoxStart{node,direction:Direction::Ltr,continuation:false,
            padding_start:LayoutUnit::ZERO,border_start:LayoutUnit::ZERO,margin_start:LayoutUnit::ZERO,
            vertical_align:VerticalAlign::Sub,paint_only:false},0..0,0);
    }
    items.push_text(text,0,0);
    if boxed {
        items.push(ItemKind::InlineBoxEnd{node,padding_end:LayoutUnit::ZERO,border_end:LayoutUnit::ZERO,
            margin_end:LayoutUnit::ZERO},text.len()..text.len(),0);
    }
    let mut shaper=DeterministicShaper{em:2.5};
    let style=TextStyle{white_space:WhiteSpace::PreWrap,..Default::default()};
    let p=Prepared::new(&items,&[style],Settings::default(),&mut shaper).unwrap();
    let p=p.as_ref();
    let mut job=PaintJob::new(p,0,*p.breaks.last().unwrap(),LayoutUnit::ZERO,1.,22.);
    while job.find_ends(p){}
    let mut row=vec![job.end as u32];
    loop {
        let old=phase(&job.phase);
        let cursor=job.visual_cursor;
        let before=job.slots.len();
        let result=job.step(p,&mut shaper);
        let new=if result==Poll::Ready(true){17}else{phase(&job.phase)};
        let (reply,idx)=match old {
            0=>((matches!(job.phase,Phase::Trim))as u32,0),
            1=>((before<job.end)as u32,0),
            2=>(match new{7=>0,6=>1,2=>2,5=>3,4=>4,3=>5,_=>unreachable!()},job.cluster_end as u32),
            3=>(match new{4=>2,5=>3,_=>result.is_pending() as u32},0),
            4=>((new==4)as u32,0),
            5=>(0,job.run_start as u32),
            6=>((new==7)as u32,0),
            7=>(0,0),
            8=>(match new{12=>1,9=>2,_=>0},0),
            9|12=>(if cursor==job.order.len(){0}else if new==old+1{2}else if new==16{3}else{1},0),
            10|11|14|16=>((new==old)as u32,0),
            13=>(match new{13=>1,16=>2,_=>0},0),
            15=>((before>0)as u32,0),
            _=>unreachable!()
        };
        let next=match new {
            1=>job.slots.len(),5|7=>job.cursor,9..=14|16=>job.visual_cursor,_=>usize::MAX,
        };
        row.extend([old,reply,idx,new,next as u32]);
        if new==17{break}
    }
    emit(&row);
}
