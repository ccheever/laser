#[test]
fn button_offers_and_labels(){
    let displays=[Display::None,Display::Inline,Display::Block,Display::InlineBlock,Display::Flex,Display::InlineFlex,Display::Grid,
        Display::InlineGrid,Display::FlowRoot,Display::Contents,Display::GridLanes,Display::InlineGridLanes,Display::Table,Display::TableCell,Display::TableRow];
    for display in displays{
        for leaf_sizing in [LeafSizing::Button,LeafSizing::Intrinsic,LeafSizing::Block{em:[1,2]},LeafSizing::BlockText,LeafSizing::Replaced{ratio_from_host:true}]{
            let mut s=BoxStyle{display,leaf_sizing,..Default::default()};
            let _=configure_button_content(&mut s);
        }
        for parent in [None,Some(Display::Block),Some(Display::InlineBlock),Some(Display::Flex)]{
            for pos in [Position::Static,Position::Relative,Position::Absolute,Position::Fixed,Position::Sticky]{
                for float in [FloatSide::None,FloatSide::Left]{
                    for length in [LengthValue::Auto,LengthValue::Px(1.)]{
                        let mut s=BoxStyle{display,position:pos,float,..Default::default()};
                        s.size[0]=length;
                        let _=button_fits(&s,parent);
                    }
                }
            }
        }
    }
    let mut seed=48439u32;
    let mut rand=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    for i in 0..2048{
        let mut style=||{
            let v=rand();
            let mut s=BoxStyle{display:displays[(v%9) as usize],..Default::default()};
            let size=[LengthValue::Auto,LengthValue::Px(6.),LengthValue::Percent(0.25),LengthValue::Auto];
            s.size=[size[(v>>6&3)as usize],size[(v>>8&3)as usize]];
            if v&1024!=0{s.inset[0]=LengthValue::Px(1.)}
            if v&2048!=0{s.inset[3]=LengthValue::Px(1.)}
            s.position=[Position::Static,Position::Relative,Position::Absolute,Position::Fixed][(v>>12&3)as usize];
            if v&16384!=0{s.overflow=[Overflow::Auto;2]}
            if v&32768!=0{s.leaf_sizing=LeafSizing::Button}
            if v&65536!=0{s.align_items=AlignItems::Baseline}
            s
        };
        let mut t=SimpleTree::default();let a=t.insert(None,style());let b=t.insert(Some(a),style());
        let owner=t.insert(Some(b),style());let child=t.insert(Some(owner),style());
        if i%4!=0{t.set_text(child,"word".into());}
        if i%3==0{let grand=t.insert(Some(child),style());t.set_text(grand,"grand".into());}
        let _=crate::check_button_contents(&t,owner);
        let _=crate::button_scope::check_button_contents_with_clamped_labels(&t,owner);
    }
    for mask in 0..32{
        let mut p=ConstraintSpace::default();
        let v=LayoutUnit::from_raw(16);
        if mask&1!=0{p.fixed[0]=Some((v,Definite(true)))}
        if mask&2!=0{p.available[0]=Available::Definite(v)}
        if mask&4!=0{p.fragmentainer=Some(Fragmentainer{available_block:v,break_rules:BreakRules(0)})}
        let k=if mask&8!=0{QuestionKind::Measure(p)}else{QuestionKind::Layout(p)};
        let _=ButtonFrame::new(&k,mask&16!=0,|_|Err(LayoutRefusal::UnsupportedSpace));
    }
}
#[test]
fn control_transition_edges(){
    let mut seed=1921832u32;
    let mut rand=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);LayoutUnit::from_raw(seed as i32)};
    for n in 0..1024u32{
        let bit=|k:u32|(n>>k)&1;
        let (a,b,c,d,e,f,g,h,i,j)=(bit(0),bit(1),bit(2),bit(3),bit(4),bit(5),bit(6),bit(7),bit(8),bit(9));
        let (v,w,x,y,z)=(rand(),rand(),rand(),rand(),rand());
        let pass=n%3;
        let tag=n%4;
        observe(&[5,a,b],&[if a!=0{0}else{1+b}]);
        observe(&[6,a,b],&[a,b]);
        for width in [v,w]{
            let row=[4,pass,a,ct_raw(v),ct_raw(width),b,c,ct_raw(w),ct_raw(x),ct_raw(y)];
            match pass{
                0 if b==0&&c==0=>observe(&row,&[3,ct_raw(w-x-y)]),
                0=>observe(&row,&[]),
                1 if a==0||width>v=>observe(&row,&[1]),
                _=>observe(&row,&[2])
            }
        }
        let mut p=ConstraintSpace::default();
        p.available[0]=Available::Definite(v);
        let mut actual=ButtonFrame::new(&QuestionKind::Layout(p),true,|_|Err(LayoutRefusal::UnsupportedSpace));
        actual.fitted();actual.widths.push(y);actual.fitted();actual.widths.push(z);actual.fitted();
        observe(&[11,pass,a,n],&[if pass!=2&&a==0{n}else{0}]);
        let row=[12,pass,b,ct_raw(y)];
        if b!=0&&pass!=2{observe(&row,&[1,ct_raw(y)])}else{observe(&row,&[])}
        let display=if c!=0{Display::Block}else{Display::Inline};
        for read in 0..3{
            let action=if a!=0&&(b!=0||c==0){1}else if read==0{2}else if read==2{0}else if a==0{5}else if d!=0{3}else if e!=0{4}else{0};
            observe(&[13,a,b,display as u32,read,d,e,n],&[action,if action==1||action==4{n+1}else{0}]);
        }
        let rem=n as i64%5-2;
        let row=[14,1,ct_raw(v),ct_raw(x),a,ct_raw(w),n,b,c,rem as u32,(rem>>32)as u32,d,ct_raw(y)*d,e,f,pass];
        if a!=0&&v>=w{observe(&row,&[])}else{
            let next=rem-1;let new=d==0&&next<=0;
            let mixed=if new&&e*f!=0{if pass==0&&next==0{3}else{2}}else{pass};
            observe(&row,&[1,n+1,if new{1}else{b},b|c,next as u32,(next>>32)as u32,d|(new as u32),if new{ct_raw(v+x)}else{d*ct_raw(y)},mixed]);
        }
        let row=[15,pass,a,ct_raw(v),b,c,ct_raw(w),ct_raw(x),d,ct_raw(y),ct_raw(z)];
        if pass==0{observe(&row,&[1])}else if a==0{observe(&row,&[])}else if pass>1{observe(&row,&[2])}
        else if b*c==0{observe(&row,&[3])}else{let size=v+w+x;observe(&row,&[4,ct_raw(size),ct_raw(if d==1{y}else{z+size})])}
        let row=[18,tag,1,a,(n>>3)%4];
        observe(&[18,tag],&[match tag{1|2=>tag,_=>0}]);
        observe(&row,&[if tag!=0||a==0||row[4]==1{3}else if row[4]==0{4}else if row[4]==2{5}else{6}]);
        observe(&[18,tag,2,pass],&[7+pass]);
        let env=(ct_raw(y) as u64)<<32|ct_raw(x) as u64;let epoch=(ct_raw(z) as u64)<<32|ct_raw(w) as u64;
        let revision=env.rotate_left(29)^epoch;
        let row=[19,a,rem as u32,(rem>>32)as u32,pass,tag%3,ct_raw(v),b,c,env as u32,(env>>32)as u32,epoch as u32,(epoch>>32)as u32];
        if a==0||rem>=0{observe(&row,&[])}else if pass==0{observe(&row,&[1])}
        else if pass==1&&tag%3!=2&&v>LayoutUnit::ZERO&&b+c==0{observe(&row,&[2,revision as u32,(revision>>32) as u32])}
        else{observe(&row,&[3])}
        observe(&[20,ct_raw(v),ct_raw(w),ct_raw(x),ct_raw(y),ct_raw(z)],&[ct_raw((v+w+x).min(z).max(y))]);
        observe(&[21,tag],&[match tag{0=>0,3=>2,_=>1}]);
        for left in [0,1,63,64]{
            let row=[22,a,b,left];
            if a==0{observe(&row,&[1])}else if left>0{observe(&row,&[3,left-1])}
            else if b!=0{observe(&row,&[2,64])}else{observe(&row,&[])}
        }
        let _=(g,h,i,j);
    }
    observe(&[14],&[]);
    for width in [0.,-1.,0.25,1.,1.015625,f32::INFINITY,f32::NAN]{
        for room in [0,1,15,16,63,64,65,66]{
            for run in 0..3{for glyph in 0..3{for id in 0..2{
                let good=run==1&&glyph==1&&id!=0&&width>0.&&f64::from(width)<=LayoutUnit::from_raw(room).to_f64();
                observe(&[17,run,glyph,id,width.to_bits(),room as u32],&[good as u32]);
            }}}
        }
    }
    let mut row=[16,1,1,1,1,1,1,0,0,0,0,1,1,100,4,5,36,24,43];
    observe(&row,&[1,24]);
    for (i,v) in [(1,0),(1,2),(2,0),(3,0),(3,2),(4,0),(5,0),(6,0),(7,1),(8,1),(9,3),(10,4),(11,0),(12,0)]{
        let mut r=row;r[i]=v;observe(&r,&[]);
    }
    row[7]=2;row[16]=74;observe(&row,&[1,17]);
    for words in [0u32,16,32,0x80000000]{
        let limit=words/4;
        for n in [0,limit.saturating_sub(1),limit,limit+1]{
            for writes in [n,limit]{
                let want=if words==0{16}else if n>=limit{words.checked_mul(2).unwrap_or(u32::MAX)}else if writes>=limit{words}else{0};
                observe(&[23,words,n,writes],&[want]);
            }
        }
    }
}

#[test]
fn shifted_baselines_columns_and_inset_labels(){
    let px=LengthValue::Px(8.);
    let block=||BoxStyle{display:Display::Block,..Default::default()};
    let visit=|tree:&SimpleTree,owner:NodeKey|{
        let _=crate::check_button_contents(tree,owner);
        let _=crate::button_scope::check_button_contents_with_clamped_labels(tree,owner);
    };
    for n in 0..512u32{
        let flag=|v:u32|n&v!=0;
        let mut t=SimpleTree::default();
        let mut a=block();
        a.display=if flag(1){Display::Grid}else{Display::Flex};
        if !flag(2){a.align_items=AlignItems::Baseline}
        a.flex_direction=if flag(4){FlexDirection::Column}else if flag(8){FlexDirection::RowReverse}else{FlexDirection::Row};
        let outer=t.insert(None,a);
        let mut p=block();if flag(16){p.align_self=AlignSelf::Baseline}
        if flag(32){p.position=Position::Absolute}
        let parent=t.insert(Some(outer),p);
        if flag(64){t.set_text(parent,"parent".into())}
        if flag(128){t.insert(Some(parent),block());}
        let mut b=block();b.display=Display::Flex;b.position=Position::Relative;b.overflow=[Overflow::Scroll;2];
        b.inset[0]=if flag(256){LengthValue::Px(-0.)}else{px};
        let owner=t.insert(Some(parent),b);t.insert(Some(owner),block());visit(&t,owner)
    }
    for n in 0..1024u32{
        let flag=|v:u32|n&v!=0;
        let mut t=SimpleTree::default();
        let mut p=block();if flag(1){p.column_style_mut().count=core::num::NonZeroU16::new(2)}
        if flag(2){p.display=Display::Flex;p.overflow=[Overflow::Auto;2];p.size[1]=LengthValue::Percent(0.5)}
        let parent=t.insert(None,p);
        let mut b=block();
        if flag(4){b.column_style_mut().width=Some(LayoutUnit::from_raw(1024))}
        if flag(8){b.size=[px;2]}if flag(16){b.position=Position::Relative}
        let owner=t.insert(Some(parent),b);
        let mut s=block();
        s.position=if flag(32){Position::Absolute}else{Position::Relative};
        s.size[0]=if flag(64){LengthValue::Percent(0.3)}else if flag(128){px}else{LengthValue::Auto};
        if !flag(256){s.inset[0]=px}
        if !flag(512){s.inset[3]=px}
        let node=t.insert(Some(owner),s);
        t.set_text(node,"test".into());t.set_paragraph_limit_local(node,core::num::NonZeroU32::new(2));
        visit(&t,owner);
        let mut inner=block();inner.display=Display::Inline;
        t.insert(Some(node),inner);visit(&t,owner)
    }
    observe(&[14,1,10,12,1,10],&[]);
    observe(&[14,1,9,12,1,10],&[1,1,1,0,u32::MAX,u32::MAX,1,21,0]);
}

#[test]
fn label_gate_neighbors(){
    let px=LengthValue::Px(7.);
    let block=||BoxStyle{display:Display::Block,..Default::default()};
    for n in 0..1024u32{
        let flag=|k:u32|n&k!=0;
        let mut t=SimpleTree::default();
        let mut b=block();
        if flag(1){b.column_style_mut().width=Some(LayoutUnit::from_raw(1))}
        if flag(2){b.size=[px;2]}
        let owner=t.insert(None,b);
        let mut check=|t:&SimpleTree|{
            let _=crate::check_button_contents(t,owner);
            let _=crate::button_scope::check_button_contents_with_clamped_labels(t,owner);
        };
        check(&t);
        let mut p=block();
        if flag(4){p.display=Display::Flex}
        if flag(8){p.column_style_mut().width=Some(LayoutUnit::from_raw(9))}
        let parent=t.insert(Some(owner),p);
        let mut label=block();
        label.display=if flag(16){Display::Inline}else{Display::Block};
        label.size[0]=if flag(32){px}else{LengthValue::Auto};
        label.size[1]=if flag(64){px}else{LengthValue::Auto};
        if flag(128){label.overflow=[Overflow::Auto;2]}
        if flag(256){label.position=Position::Absolute}
        let n=t.insert(Some(if flag(512){owner}else{parent}),label);
        t.set_text(n,"letter".into());check(&t);
    }
    for n in 0..128u32{
        let mut t=SimpleTree::default();
        let mut b=block();b.size=[px;2];b.position=Position::Relative;
        if n&1!=0{b.display=Display::Flex}
        if n&2!=0{b.column_style_mut().width=Some(LayoutUnit::from_raw(2))}
        let owner=t.insert(None,b);
        let mut s=block();s.size[0]=LengthValue::Percent(0.5);
        if n&4!=0{s.display=Display::Flex}
        if n&8!=0{s.overflow=[Overflow::Auto;2]}
        if n&16!=0{s.size[1]=px}
        let child=t.insert(Some(owner),s);
        if n&32!=0{t.set_text(child,"label".into())}
        if n&64!=0{t.insert(Some(child),block());}
        let _=crate::button_scope::check_button_contents_with_clamped_labels(&t,owner);
    }
}
