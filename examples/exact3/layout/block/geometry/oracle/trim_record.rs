fn lb_trim_record(tag:u32,rows:Vec<Vec<u8>>,out:&Result<Vec<(NodeKey,usize)>,&'static str>){
    use std::io::Write;
    let (status,edges):(u32,&[(NodeKey,usize)])=match out {
        Ok(v)=>(0,v),
        Err("margin-trim block container")=>(2,&[]),
        Err("margin-trim block flow")=>(3,&[]),
        Err("margin-trim requires layout")=>(4,&[]),
        Err("margin-trim invalid length")=>(5,&[]),
        Err(e)=>panic!("unexpected trim error {e:?}"),
    };
    let mut packet=b"LBT1".to_vec();
    let header=[0,tag,rows.len() as u32,status,edges.len() as u32];
    packet.extend_from_slice(header.map(u32::to_le_bytes).as_flattened());
    for row in rows {
        packet.extend_from_slice(&(row.len() as u32).to_le_bytes());
        packet.extend_from_slice(&row);
    }
    for (key,side) in edges {
        packet.extend_from_slice([key.index,key.generation,*side as u32].map(u32::to_le_bytes).as_flattened());
    }
    let n=(packet.len()-4) as u32;
    packet[4..8].copy_from_slice(&n.to_le_bytes());
    packet.extend_from_slice(b"LBT!");
    std::io::stdout().write_all(&packet).unwrap();
}

#[test]
fn lb_trim_extra(){
    for i in 0..41 {
        for mode in [WritingMode::HorizontalTb,WritingMode::VerticalLr,WritingMode::VerticalRl,
                     WritingMode::SidewaysRl,WritingMode::SidewaysLr] {
            let mut tree=SimpleTree::default();
            let mut s=BoxStyle{display:Display::Block,..Default::default()};
            s.writing.mode=mode;
            let root=tree.insert(None,BoxStyle{display:match i {
                0=>Display::Inline,1=>Display::FlowRoot,2=>Display::InlineBlock,_=>Display::Block
            },..s.clone()});
            let leaf=|tree:&mut SimpleTree,node| {
                let m=LeafMetrics::fixed([LayoutUnit::from_raw(64);2]);
                tree.set_measured_leaf(node,tree.epoch(node),Some(alloc::rc::Rc::new(m))).unwrap();
            };
            if i==37 {leaf(&mut tree,root);}
            if i==38 || i==39 {
                let mut owner=s.clone();
                let mut cols=ColumnStyle::INITIAL;
                if i==38 {cols.count=core::num::NonZeroU16::new(2);}
                if i==39 {cols.width=Some(LayoutUnit::from_raw(64));}
                owner.columns=Some(Box::new(cols));
                tree.set_style(root,owner);
            }
            if i==3 {tree.set_text(root,"x".into());}
            if i!=4 && i!=37 {
                let mut parent=root;
                for n in 0..match i {5|6=>44,7..=9=>5,_=>1} {
                    let mut child=s.clone();
                    if (i==7 || i==8 || i==9) && n<3 { child.size[1]=LengthValue::Px(0.); }
                    if i==6 || i==8 {tree.insert(Some(parent),s.clone());}
                    parent=tree.insert(Some(parent),child);
                }
                let mut child=s.clone();
                match i {
                    7|8|10=>child.size[1]=LengthValue::Px(2.),
                    11=>child.size[1]=LengthValue::Px(-1.),
                    12=>child.clear=ClearSide::Both,
                    13=>child.position=Position::Sticky,
                    14=>child.display=Display::Inline,
                    15=>child.display=Display::None,
                    16=>child.position=Position::Absolute,
                    17=>child.float=FloatSide::Left,
                    18=>child.display=Display::FlowRoot,
                    19=>child.display=Display::Grid,
                    20=>child.display=Display::Flex,
                    21=>child.writing.mode=WritingMode::VerticalRl,
                    22=>child.aspect_ratio=Some(AspectRatio::new(1.,2.)),
                    23=>child.min_size[1]=LengthValue::Px(1.),
                    24=>child.max_size[1]=LengthValue::Px(2.),
                    25=>child.padding=[LengthValue::Percent(0.);4],
                    26=>child.padding=[LengthValue::Px(2.);4],
                    27=>child.padding[1]=LengthValue::Px(f32::NAN),
                    28=>child.size[1]=LengthValue::Px(f32::INFINITY),
                    29=>child.size[1]=LengthValue::Px(-0.),
                    30=>child.min_size[1]=LengthValue::Px(-0.),
                    31=>child.padding[0]=LengthValue::Px(-1.),
                    32=>child.position=Position::Fixed,
                    33=>child.size[1]=LengthValue::Percent(0.5),
                    34=>child.size[1]=LengthValue::Px(f32::MAX),
                    _=>{}
                }
                let id=tree.insert(Some(parent),child);
                if i==40 {leaf(&mut tree,id);}
                if i==35 {tree.set_text(id,"inline".into());}
                if i==36 {tree.insert(Some(root),BoxStyle{display:Display::Inline,..s.clone()});}
            }
            for trim in [BlockMarginTrim::Start,BlockMarginTrim::End,BlockMarginTrim::Both] {
                let _=trim.resolve(&tree,root);
            }
        }
    }
    let mut seed=0xd39f12a7u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    for _ in 0..96 {
        let mut tree=SimpleTree::default();
        let s=BoxStyle{display:Display::Block,..Default::default()};
        let root=tree.insert(None,s.clone());
        let mut keys=vec![root];
        for _ in 0..(1+next()%27) {
            let parent=keys[next() as usize%keys.len()];
            let mut child=s.clone();
            match next()%16 {
                0=>child.size[1]=LengthValue::Px(0.),
                1=>child.size[1]=LengthValue::Px(4.),
                2=>child.display=Display::None,
                3=>child.padding[0]=LengthValue::Px(2.),
                4=>child.padding[2]=LengthValue::Px(2.),
                5=>child.position=Position::Sticky,
                6=>child.float=FloatSide::Right,
                7=>child.min_size[1]=LengthValue::Px(-1.),
                8=>child.display=Display::Grid,
                _=>{}
            }
            keys.push(tree.insert(Some(parent),child));
        }
        for trim in [BlockMarginTrim::Start,BlockMarginTrim::End,BlockMarginTrim::Both] {
            let _=trim.resolve(&tree,root);
        }
    }
}
