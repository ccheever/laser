// The first return of each binding in this trace has a stock counterpart.
// Native status words encode completion of the corresponding Rust operation.
// For output loans only the scalar result is replaced. The writes stay live.
fn witness(choose: extern "C" fn(i32,u64,u64)->u64) {
    let slot: i32=std::env::args().nth(3).unwrap().parse().unwrap();
    let name=NAMES[slot as usize];
    let styles=[TextStyle {white_space:Normal,..Default::default()}];
    let original=original::Items::plain("a  b");
    let a=stock::phase_one(&original,&styles);
    let first=a.cells[0];
    let typed=original::Items::plain(&"\t".repeat(2049));
    let long=stock::phase_one(&original::Items::plain(&"文".repeat(1025)),&styles);
    let mut boxes=original::Items::default();
    let mut projected=items::Items::default();
    macro_rules! compose {
        ($v:ident,$m:ident) => {{
            use $m::ItemKind::*;
            let node=NodeKey::default();
            $v.push(InlineBoxStart {node,direction:Direction::Ltr,continuation:false,
                padding_start:LayoutUnit::ZERO,border_start:LayoutUnit::ZERO,margin_start:LayoutUnit::ZERO,
                vertical_align:Default::default(),paint_only:false},0..0,0);
            $v.push(AtomicInline {node,width:LayoutUnit::ZERO,height:LayoutUnit::ZERO,
                baseline:LayoutUnit::ZERO,vertical_align:Default::default(),out_of_flow:false},0..1,0);
            $v.push(InlineBoxEnd {node,padding_end:LayoutUnit::ZERO,border_end:LayoutUnit::ZERO,
                margin_end:LayoutUnit::ZERO},1..1,0);
        }};
    }
    compose!(boxes,original);
    let edges=stock::phase_one(&boxes,&styles);
    let atom=edges.cells.iter().position(|c| c.is_atomic()).unwrap();
    let plain=stock::phase_one(&original::Items::plain("x"),&styles);
    let success=a.text.as_str()=="a b" && edges.atomic(atom).is_some() && typed.items().len()==2049;
    assert!(success);
    let rust=match name {
        "none"=>0,
        "te_collapses"=>stock::collapses(Normal) as u64,
        "te_wraps"=>stock::wraps(Normal) as u64,
        "te_phase_two"=>stock::phase_two(Normal) as u64,
        "te_collapse_normal"=>match stock::collapse_normal("a") {
            Cow::Borrowed(_)=>-3i64 as u64, Cow::Owned(s)=>s.len() as u64
        },
        "te_item_kind_glyphless_interval"=>typed.items()[0].kind.glyphless_interval() as u64,
        "te_flow_clean"=>(a.text.as_str()==original.text()) as u64,
        "te_flow_plain_page"=>((plain.cells.len() as u64)<<32)|plain.text.len() as u64,
        "te_flow_finish_indices"=>long.text.len() as u64,
        "te_flow_needs_indices"=>(a.cells.len()!=a.text.len() && a.cells.len()>1024) as u64,
        "te_flow_styles_valid"=>a.styles_valid(&styles) as u64,
        "te_flow_style"=>a.style(0) as u64,
        "te_flow_index"=>a.index(1) as u64,
        "te_flow_source_pair"=>((a.source_end(0) as u64)<<32)|a.source_start(0) as u64,
        "te_flow_item_kind"=>match a.cell_kind(0) { original::ItemKind::Text=>0,_=>unreachable!() },
        "te_flow_raw_plan"=>first.ch() as u64,
        "te_flow_edge_range"=>(edges.edges.iter().take_while(|e| e.bytes.start==0).count() as u64)<<32,
        "te_flow_atomic_slot"=>edges.cells[..atom].iter().filter(|c| c.is_atomic()).count() as u64,
        "te_flow_same_run"=>(a.style(0)==a.style(1) && a.edges.is_empty()) as u64,
        "te_flow_decoration"=>match edges.edges[0].kind {
            original::ItemKind::InlineBoxStart{paint_only,..}=>(!paint_only) as u64,_=>unreachable!()
        },
        CELL_WORDS
        "paragraph.byte_count"=>a.text.len() as u64,
        "paragraph.request"|"paragraph.window"=>-3i64 as u64,
        "paragraph.count"=>a.cells.len() as u64,
        "paragraph.edge_count"=>a.edges.len() as u64,
        "paragraph.properties"=>a.cells.iter().enumerate().any(|(i,c)|
            a.source(i)!=(c.byte()..c.byte()+c.ch().len_utf8())) as u64,
        "paragraph.steps"=>work::Work::default().steps as u64,
        "paragraph.finish"|"paragraph.ingest"|"store.append"=>(!success) as u64,
        "store.add_atomic"=>edges.cells[..atom].iter().filter(|c| c.is_atomic()).count() as u64,
        "store.count"=>original::Items::default().items().len() as u64,
        "store.length"=>typed.text().len() as u64,
        "store.offset"=>original.utf16_offset(1).unwrap() as u64,
        "store.release"=>if typed.items().len()>2048 {2}else{1},
        "store.front"=>typed.items().chunks(256).enumerate().next().unwrap().0 as u64,
        "store.front_count"=>typed.items().chunks(256).next().unwrap().len() as u64,
        "store.page"=>boxes.items().iter().position(|r| matches!(r.kind,original::ItemKind::AtomicInline{..})).unwrap() as u64/256,
        "store.position"=>boxes.items().iter().position(|r| matches!(r.kind,original::ItemKind::AtomicInline{..})).unwrap() as u64%256,
        STATUS_WORDS=>success as u64,
        _=>panic!("missing stock witness for {name}"),
    };
    engine_k::arm(slot,rust,choose);
    paragraph_k::arm(slot,rust,choose);
    let arena=exact_layout::FragmentArena::default();
    let mut pending=items::Items::with_releases(arena.clone());
    pending.push_text(&"\t".repeat(2049),0,0);
    assert_eq!(pending.text(),typed.text());
    assert_eq!(pending.items().len(),typed.items().len());
    assert_eq!(pending.items()[0].kind.glyphless_interval(),typed.items()[0].kind.glyphless_interval());
    drop(pending);
    let mut queue=arena.release_queue();
    let mut drained=0;
    while queue.drain(1)==1 { drained+=1; }
    assert_eq!(drained,10);
    assert_eq!(stock::collapses(Normal),flow::collapses(Normal));
    assert_eq!(stock::wraps(Normal),flow::wraps(Normal));
    assert_eq!(stock::phase_two(Normal) as u32,flow::phase_two(Normal) as u32);
    assert!(matches!(flow::collapse_normal("a"),Cow::Borrowed("a")));
    assert!(matches!(flow::collapse_windows("a",4),Cow::Borrowed("a")));
    let bitems=items::Items::plain("a  b");
    assert_eq!(bitems.utf16_offset(1),original.utf16_offset(1));
    if name=="paragraph.steps" {
        use std::future::Future;
        let mut w=work::Work::scheduled(Default::default());
        w.steps=255;
        let mut job=Box::pin(flow::collapsed(&bitems,&styles,true,true,&mut w));
        assert!(job.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())).is_pending());
        drop(job);
        assert_eq!(w.steps,0);
    }
    let mut w=work::Work::default();
    let b={
        use std::future::Future;
        let mut job=Box::pin(flow::collapsed(&bitems,&styles,true,true,&mut w));
        match job.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
            std::task::Poll::Ready(flow)=>flow,
            std::task::Poll::Pending=>panic!("unscheduled work yielded"),
        }
    };
    assert_eq!(w.steps,0);
    assert_eq!(a.text,b.text);
    assert_eq!(a.cells.len(),b.cells.len());
    assert_eq!(a.index(1),b.index(1));
    assert_eq!(a.style(0),b.style(0));
    assert_eq!(a.source(0),b.source(0));
    assert_eq!(a.styles_valid(&styles),b.styles_valid(&styles));
    for i in 0..a.cells.len() {assert_eq!(a.source(i),b.source(i));}
    let second=b.cells[0];
    CELL_CHECKS
    assert_eq!(format!("{:?}",a.cell_kind(0)),format!("{:?}",b.cell_kind(0)));
    let mut copy=items::Flow::default();
    copy.push_copied_cell(&b,0);
    assert_eq!(copy.cells[0],second);
    let x=flow::phase_one(&items::Items::plain("x"),&styles);
    assert_eq!(x.text,plain.text);
    assert_eq!(x.cells.len(),plain.cells.len());
    let y=flow::phase_one(&items::Items::plain(&"文".repeat(1025)),&styles);
    assert_eq!(y.index(2),long.index(2));
    compose!(projected,items);
    let z=flow::phase_one(&projected,&styles);
    assert_eq!(format!("{:?}",edges.edges),format!("{:?}",z.edges));
    assert_eq!(format!("{:?}",edges.atomic(atom)),format!("{:?}",z.atomic(atom)));
    assert_eq!(z.opening_decorations_at(0).collect::<Vec<_>>(),vec![true]);
    assert!(b.same_text_item(0,1));
}
