trait LbRecord {
    fn pack(&self,out:&mut LbWords);
}
impl LbRecord for U {
    fn pack(&self,o:&mut LbWords){o[1]=self.raw() as u32;}
}
impl LbRecord for bool {
    fn pack(&self,o:&mut LbWords){o[1]=*self as u32;}
}
impl LbRecord for [U;2] {
    fn pack(&self,o:&mut LbWords){o[1]=self[0].raw() as u32;o[2]=self[1].raw() as u32;}
}
impl LbRecord for MinMaxSizes {
    fn pack(&self,o:&mut LbWords){[self.min_content,self.max_content].pack(o);}
}
impl LbRecord for LayoutSides {
    fn pack(&self,o:&mut LbWords){o[1..5].copy_from_slice(&[self.top,self.right,self.bottom,self.left].map(|v|v.raw() as u32));}
}
impl LbRecord for Metrics {
    fn pack(&self,o:&mut LbWords){
        for (i,word) in lb_base(0,0,0,self)[12..].chunks_exact(4).enumerate(){
            o[1+i]=u32::from_le_bytes(word.try_into().unwrap());
        }
    }
}
impl LbRecord for Option<U> {
    fn pack(&self,o:&mut LbWords){o[1]=self.is_some() as u32;o[2]=self.unwrap_or_default().raw() as u32;}
}
impl LbRecord for (U,bool) {
    fn pack(&self,o:&mut LbWords){o[1]=self.0.raw() as u32;o[2]=self.1 as u32;}
}
impl<T:LbRecord> LbRecord for Result<T,UnitDiagnostic>{
    fn pack(&self,o:&mut LbWords){
        match self {
            Ok(v)=>v.pack(o),
            Err(UnitDiagnostic::NanInput)=>o[0]=1,
            Err(UnitDiagnostic::Saturated)=>o[0]=2,
            Err(UnitDiagnostic::NeedsIntrinsicSize)=>o[0]=7,
            Err(e)=>panic!("unexpected {e:?}"),
        }
    }
}
fn lb_value_record<T:LbRecord>(data:Vec<u8>,value:T)->T{
    use std::io::Write;
    let mut out=[0;21];
    value.pack(&mut out);
    let mut packet=b"LBV1".to_vec();
    packet.extend_from_slice(&(data.len() as u32).to_le_bytes());
    packet.extend_from_slice(&data);
    packet.extend_from_slice(out.map(u32::to_le_bytes).as_flattened());
    packet.extend_from_slice(b"LBV!");
    std::io::stdout().write_all(&packet).unwrap();
    value
}

#[test]
fn lb_value_cases(){
    use LengthValue::*;
    let mut seed=0x7459ab12u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let mut calc=CalcTable::default();
    let id=calc.insert(CalcExpression{px:0.25,fraction:0.5,percent:"12.25".parse().unwrap()});
    let values=[Px(2.),Px(-7.),Auto,Percent(0.2),Calc(id),Keyword(SizeKeyword::MinContent),
                Keyword(SizeKeyword::FitContent),Keyword(SizeKeyword::MaxContent),Keyword(SizeKeyword::Stretch),
                Px(f32::NAN),Px(f32::MAX)];
    let px=U::from_raw;
    for n in 0..500 {
        let mut s=BoxStyle::default();
        let mut sp=ConstraintSpace::default();
        sp.available[0]=[Available::MaxContent,Available::MinContent,Available::Definite(px(345))][n%3];
        sp.ignore_own_bounds[0]=next()%13==0;
        sp.ignore_own_size[0]=next()%5==0;
        let basis=(n%2==0).then_some(px(1290));
        sp.percent_basis[0]=basis;
        for i in 0..4 {
            s.margin[i]=values[next() as usize%values.len()];
            s.trimmed_margins[i]=n&(1<<i)!=0;
        }
        let _=sides(s.margin,basis,&calc);
        let _=block_margins(&s,basis,&calc);
        s.size[0]=values[next() as usize%values.len()];
        s.min_size[0]=values[next() as usize%9];
        s.max_size[0]=values[next() as usize%9];
        let mut m=Metrics::column_content(px(next() as i32%500));
        m.size[0]=(n%4==1).then_some(px(378));
        m.grows[0]=next()%7==0;
        m.definite[0]=n%3==0;
        m.edges=[px(30),px(17)];
        m.min=[px(16),px(-320)];
        m.max=[px(670),px(640)];
        let content=MinMaxSizes{min_content:px(190),max_content:px(700)};
        let _=m.inline_contribution_for(&s,&sp,&calc,content);
        let _=m.resolve_natural_width(&s,&sp,&calc,content);
        let _=m.inline_contribution(content);
        let _=m.block_bounds();
        let _=m.can_collapse_end();
        let _=m.empty();
        for a in 0..2 {
            let v=px(next() as i32%1700);
            let _=m.inner(a);
            let _=m.natural(a,v);
            let _=m.used(a,v);
            let _=m.clamp(a,v);
        }
    }
}
