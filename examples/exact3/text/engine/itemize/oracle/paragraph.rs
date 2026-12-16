use exact_layout::{FontMetrics,FontStyle,Lang,Segmentation,ShapeRequest,ShapedRun,ShaperCapabilities};
struct Provider { limit: usize, calls:Vec<u32> }
impl Shaper for Provider {
    fn shape(&mut self,_:&ShapeRequest<'_>)->ShapedRun{unreachable!()}
    fn metrics(&mut self,_:FontId)->FontMetrics{unreachable!()}
    fn fallback(&mut self,_:&str,_:&FontStyle,_:Lang)->Vec<(Range<usize>,FontId)>{unreachable!()}
    fn fallback_window_limit(&self)->usize {self.limit}
    fn fallback_window(&mut self,_:&str,r:Range<usize>,_:&FontStyle,lang:Lang)->Vec<(Range<usize>,FontId)> {
        let font=FontId(7+(r.start/6%2) as u32).at_size(if r.start%7==6 {13.}else{16.});
        self.calls.extend([r.start as u32,r.end as u32,lang.0,font.0,font.size().to_bits()]);
        vec![(0..r.len(),font)]
    }
    fn word_boundaries(&mut self,_:&str,_:Lang)->Option<Segmentation>{None}
    fn capabilities(&self)->ShaperCapabilities{Default::default()}
}
let unit=LayoutUnit::from_raw;
let mut seed=193u32;
for case in 0..72 {
    let mut random=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>24};
    let text=if case>=64 {"אא\u{ad}בcdef"}else{match case%8 {
        0=>"abcdefgh",1=>"e\u{301}aאאbcあ",2=>"ee\u{301}\u{301}abcd",3=>"あa(א)bcd",
        4=>"ab\u{ad}cdאef",5=>"ḊḊḊḊḊḊḊḊ",6=>"𐴀มaاb(א)",_=>"a\tbc d\ne",
    }};
    let mut styles=vec![TextStyle::default();3];
    let variant=case%10;
    match variant {
        1=>styles[1].font.font=FontId(3),2=>styles[1].font.size=-0.,3=>styles[1].font.weight=300,
        4=>styles[1].font.features=exact_layout::FeatureSetId(4),5=>styles[1].lang=Lang(2),
        6=>styles[1].letter_spacing=unit(-1),7=>styles[1].word_spacing=unit(4),
        8=>styles[1].vertical_align=VerticalAlign::Length(exact_layout::LengthValue::Px(1.0)),
        9=>styles[1].font.font=FontId(0).at_size(20.),_=>{}
    }
    let mut flow=Flow::default();
    let mut packed=vec![];
    for (i,(byte,ch)) in text.char_indices().enumerate() {
        let tag=if case>=32 && i==4 {case%9}else{0};
        let kind=match tag {
            1=>ItemKind::ForcedBreak,2=>ItemKind::Tab,3=>ItemKind::SoftHyphen,
            4|5=>ItemKind::EmptyInline{decorated:tag==5},6=>ItemKind::BidiControl(ch),
            7|8=>ItemKind::AtomicInline{node:NodeKey{index:3,generation:4},width:unit(0),height:unit(0),baseline:unit(0),vertical_align:VerticalAlign::Baseline,out_of_flow:tag==8},
            _=>ItemKind::Text,
        };
        let style=if case<8 {0}else if i==2 {1}else{(random()%3) as usize};
        flow.push_raw(ch,byte..byte+ch.len_utf8(),style,kind);
        packed.push(ch as u32 | tag<<24);
    }
    assert_eq!(packed.len(),8);
    flow.finish_indices();
    let mut levels=crate::bidi::resolve(text,None);
    if case>=68 {levels.levels[4]=Some(126);}
    if case%4==0 {levels.levels.clear();levels.base=0;}
    let bounds=crate::grapheme::boundaries(text);
    let (scripts,committed)=crate::work::finish(scripts(&flow,&mut Default::default()));
    let limit=[1,2,3,4,8,4096,0,9,10][case as usize/8];
    let mut row=vec![variant,limit as u32,levels.base.into(),(!levels.levels.is_empty())as u32,text.len()as u32];
    row.extend(text.bytes().map(u32::from));
    row.push(bounds.len()as u32);
    row.extend(bounds.iter().map(|&i|i as u32));
    for i in 0..8 {
        row.extend([flow.byte(i)as u32,packed[i],levels.levels.get(i).map_or(levels.base,|l|l.unwrap_or(255)) as u32,flow.style(i)as u32,scripts[i]as u32]);
    }
    let kinds=match case%5 {0=>[1,1,2,2],1=>[2,1,1,2],2=>[0,0,2,0],3=>[1,2,1,2],_=>[1,1,1,2]};
    for (i,kind) in kinds.into_iter().enumerate(){
        let byte=flow.byte([0,2,5,7][i]);
        let node=NodeKey{index:i as u32,generation:4};
        let padding=if case%3==0 {0}else{(random()%4) as i32-1};
        let border=if case%4==2 {1}else{0};
        let margin=if case%3==1 {-padding}else{0};
        let baseline=case%7!=2;
        let item=match kind {
            1=>ItemKind::InlineBoxStart{node,direction:Direction::Rtl,continuation:case%2!=0,
                padding_start:unit(padding),border_start:unit(border),margin_start:unit(margin),
                vertical_align:if baseline {VerticalAlign::Baseline}else{VerticalAlign::Sub},paint_only:case%3==0},
            2=>ItemKind::InlineBoxEnd{node,padding_end:unit(padding),border_end:unit(border),margin_end:unit(margin)},
            _=>ItemKind::Text,
        };
        row.extend([kind,byte as u32,baseline as u32,case%2,(case%3==0)as u32,padding as u32,border as u32,margin as u32]);
        flow.edges.push(crate::items::Item{kind:item,bytes:byte..byte,source:byte..byte,style:i%3});
    }
    let mut provider=Provider{limit,calls:vec![]};
    let mut work=crate::work::Work::scheduled(Default::default());
    let answer=crate::work::finish(itemize_steps(&flow,&styles,&levels,&bounds,&mut provider,&mut work));
    row.push((provider.calls.len()/5) as u32);
    row.extend(provider.calls);
    match answer {
        Err(exact_layout::LayoutRefusal::Leaf(exact_layout::LeafFailure::Unavailable))=>row.push(1),
        Err(e)=>panic!("{e:?}"),
        Ok(items)=>{
            assert_eq!(committed,items.committed_through);
            row.extend([0,items.edges.len() as u32,items.boxes.len() as u32,items.contexts.len() as u32,items.runs.len() as u32]);
            for e in items.edges {let b=e.width.to_bits();row.extend([e.byte as u32,e.start as u32,b as u32,(b>>32)as u32,e.split as u32]);}
            for c in items.contexts {row.push(c.map_or(u32::MAX,|i|i as u32));}
            for b in items.boxes {
                row.extend([b.node.index,b.parent.map_or(u32::MAX,|i|i as u32),b.style as u32,b.cells.start as u32,b.cells.end as u32,
                    b.boundaries[0]as u32+2*b.boundaries[1]as u32,b.culled as u32]);
                for p in b.edges {row.extend([p.decoration.raw()as u32,p.margin.raw()as u32]);}
            }
            for r in items.runs {row.extend([r.bytes.start as u32,r.bytes.end as u32,r.level.0 as u32,r.script as u32,r.font.0,r.font.size().to_bits(),r.style as u32]);}
        }
    }
    emit(&row);
}
