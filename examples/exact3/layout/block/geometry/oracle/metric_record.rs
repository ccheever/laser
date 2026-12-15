fn lb_metrics_record(s:&BoxStyle,sp:&ConstraintSpace,calc:&CalcTable,v:&Result<Metrics,UnitDiagnostic>) {
    use std::io::Write;
    let data=lb_metric_input(s,sp,calc);
    let mut out=[0u32;21];
    match v {
        Ok(m)=>{
            let p=m.padding;
            let unit=|x:U|x.raw() as u32;
            out[1..9].copy_from_slice(&[p.top,p.right,p.bottom,p.left,m.start.x,m.start.y,m.edges[0],m.edges[1]].map(unit));
            for a in 0..2 {
                out[9+a]=m.size[a].is_some() as u32;
                out[11+a]=unit(m.size[a].unwrap_or_default());
                out[13+a]=m.definite[a] as u32;
                out[15+a]=unit(m.min[a]);
                out[17+a]=unit(m.max[a]);
                out[19+a]=m.grows[a] as u32;
            }
        }
        Err(UnitDiagnostic::NanInput)=>out[0]=1,
        Err(UnitDiagnostic::Saturated)=>out[0]=2,
        Err(UnitDiagnostic::NeedsIntrinsicSize)=>out[0]=7,
        Err(e)=>panic!("unexpected diagnostic {e:?}"),
    }
    let mut packet=Vec::with_capacity(data.len()+96);
    packet.extend_from_slice(b"LBS1");
    packet.extend_from_slice(&(data.len() as u32).to_le_bytes());
    packet.extend_from_slice(&data);
    packet.extend_from_slice(out.map(u32::to_le_bytes).as_flattened());
    packet.extend_from_slice(b"LBS!");
    std::io::stdout().write_all(&packet).unwrap();
}

#[test]
fn lb_extra_metrics(){
    use LengthValue::*;
    let mut seed=0x9e5124u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let modes=[WritingMode::HorizontalTb,WritingMode::VerticalRl,WritingMode::VerticalLr,WritingMode::SidewaysRl,WritingMode::SidewaysLr];
    let mut calc=CalcTable::default();
    let authored="33.333".parse().unwrap();
    let id=calc.insert(CalcExpression{px:0.75,fraction:0.5,percent:authored});
    let lengths=[Auto,Px(-2.5),Px(0.),Px(11.234),Percent(0.25),AuthoredPercent(authored),Calc(id),
        Keyword(SizeKeyword::MinContent),Keyword(SizeKeyword::MaxContent),Keyword(SizeKeyword::FitContent),Keyword(SizeKeyword::Stretch)];
    let ratios=[None,Some(AspectRatio::new(1.,2.)),Some(AspectRatio::new(7.,3.)),Some(AspectRatio::new(-1.,1.)),Some(AspectRatio::new(1.,0.))];
    let u=U::from_raw;
    for n in 0..1500 {
        let mut s=BoxStyle::default();
        let mut sp=ConstraintSpace::default();
        s.writing.mode=modes[n%5];
        s.box_sizing=[BoxSizing::ContentBox,BoxSizing::BorderBox][n%2];
        s.aspect_ratio=ratios[(n/5)%5];
        s.aspect_ratio_content_box=n%7==0;
        s.scrollbar_gutter=LayoutSides{top:u(7),bottom:u(-3),left:u(23),right:u(39)};
        s.border=LayoutSides{top:u(111),bottom:u(27),left:u(3),right:u(14)};
        for i in 0..4 {
            s.margin[i]=lengths[next() as usize%7];
            s.padding[i]=lengths[next() as usize%7];
            s.trimmed_margins[i]=next()%7==0;
        }
        for a in 0..2 {
            s.overflow[a]=[Overflow::Visible,Overflow::Clip,Overflow::Scroll][next() as usize%3];
            s.size[a]=lengths[next() as usize%lengths.len()];
            s.min_size[a]=lengths[next() as usize%lengths.len()];
            s.max_size[a]=lengths[next() as usize%lengths.len()];
            sp.percent_basis[a]=(next()%3!=0).then(||u((next()%99999) as i32));
            sp.ignore_own_size[a]=next()%5==0;
            sp.ignore_own_bounds[a]=next()%7==0;
            sp.available[a]=[Available::MaxContent,Available::MinContent,Available::Definite(u((next()%18925) as i32))][next() as usize%3];
            if next()%8==0 {sp.fixed[a]=Some((u(next() as i32),Definite(n%2==0)));}
        }
        let _=Metrics::new(&s,&sp,&calc);
    }
    for x in [f32::NAN,f32::INFINITY,-0.,f32::MIN,f32::MAX] {
        let mut s=BoxStyle::default();
        s.aspect_ratio=Some(AspectRatio::new(x,1.));
        let _=Metrics::new(&s,&ConstraintSpace::default(),&calc);
        s.aspect_ratio=None;
        for l in [Px(x),Percent(x),Keyword(SizeKeyword::Content)]{
            s.padding[0]=l;
            let _=Metrics::new(&s,&ConstraintSpace::default(),&calc);
        }
    }
    for axis in 0..2 {
        for value in [Px(f32::NAN),Px(f32::INFINITY)] {
            for which in 0..3 {
                let mut s=BoxStyle::default();
                match which {
                    0=>s.size[axis]=value,
                    1=>s.min_size[axis]=value,
                    _=>s.max_size[axis]=value,
                }
                let _=Metrics::new(&s,&ConstraintSpace::default(),&calc);
            }
        }
    }
    // The stock length-math tests use Max. Cover the other comparison
    // and binary headers, with an inner tree that reads its basis.
    let term=|px, fraction|CalcValue::from(CalcExpression{px,fraction,..Default::default()});
    let min=CalcValue::compare(CalcFunction::Min,vec![term(9.,0.),term(2.,0.5)]).unwrap();
    let max=CalcValue::compare(CalcFunction::Max,vec![term(9.,0.),term(2.,0.5)]).unwrap();
    let clamp=CalcValue::compare(CalcFunction::Clamp,vec![term(1.,0.),min.clone(),term(4.,0.)]).unwrap();
    let add=CalcValue::binary(CalcOperator::Add,min.clone(),term(3.,0.25)).unwrap();
    let sub=CalcValue::binary(CalcOperator::Subtract,max.clone(),term(1.,0.1)).unwrap();
    let mul=CalcValue::binary(CalcOperator::Multiply,clamp.clone(),CalcValue::Number(2.)).unwrap();
    let div=CalcValue::binary(CalcOperator::Divide,add.clone(),CalcValue::Number(3.)).unwrap();
    let zero=CalcValue::binary(CalcOperator::Divide,term(0.,0.5),CalcValue::Number(0.)).unwrap();
    for value in [min,max,clamp,add,sub,mul,div,zero] {
        let mut t=CalcTable::default();
        let mut s=BoxStyle::default();
        let id=t.insert_value(value);
        s.size[0]=Calc(id);
        for b in [None,Some(u(0)),Some(u(64)),Some(u(641)),Some(u(10000))]{
            let sp=ConstraintSpace{percent_basis:[b,None],..Default::default()};
            let _=Metrics::new(&s,&sp,&t);
        }
    }
}
