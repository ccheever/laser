#[test]
fn alignment_limits(){
    let mut seed=0x91382e74u32;
    for mode in [AlignContent::Normal,AlignContent::Stretch,AlignContent::End,AlignContent::Start,
        AlignContent::FlexStart,AlignContent::FlexEnd,AlignContent::Center,AlignContent::SpaceAround,
        AlignContent::SpaceBetween,AlignContent::SpaceEvenly,AlignContent::Baseline,AlignContent::LastBaseline]{
        let mut a=Alignment::new(&BoxStyle{align_content:mode,..Default::default()});
        for v in [i32::MIN,-1,0,1,2,3,i32::MAX]{a.begin(U::from_raw(v));}
        for _ in 0..256{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            a.begin(U::from_raw(seed as i32));
        }
    }
    let mut scroll=ScrollContent::default();
    for dy in [U::MAX,U::MIN,U::MIN,Z,U::MAX]{scroll.shift_block(dy);}
}
#[test]
fn align_children_and_lines(){
    for dy in [U::MAX,U::from_raw(3),Z]{
        for y in [U::MIN,U::from_raw(-12),Z,U::MAX]{
            let mut f=MeasuredBlockFrame::new(&QuestionKind::Layout(Default::default()));
            f.baselines=Baselines{first:Some(y),last:Some(U::from_raw(3))};
            f.overflow.y=y;f.overflow.height=U::from_raw(7);
            f.extras().scroll_content=Some(ScrollContent::default());
            let rect=LayoutRect{y,..Default::default()};
            let cb=PositioningContainer{padding_box:rect,writing:Default::default()};
            for containing_block in [Some(cb),None]{
                f.extras().pending_oof.push_back(OutOfFlow{node:NodeKey{index:4,generation:3},
                    static_position:point(Z,y),static_writing:Default::default(),static_rect:None,containing_block});
            }
            let mut pending=crate::line_output::Pending::default();
            crate::line_output::PendingLines::push(&mut pending,LineRecord{origin:point(Z,y),
                text_ranges:vec![LineTextRange{character:' ',position:point(Z,y),source:0..1,width:Z}],..Default::default()});
            f.lines=Some(Box::new(pending));
            let mut a=Alignment::new(&BoxStyle{align_content:AlignContent::End,..Default::default()});
            let _=a.begin(dy);
            for _ in 0..4{assert!(!a.step(&mut f));}
            assert!(a.step(&mut f));
        }
    }
}
