// Scratch Rust bridge. Wire fields follow the exchange schema. No length
// resolution, keyword selection or dimension calculation lives here.
pub(crate) fn lb_metric_input(s: &BoxStyle, sp: &ConstraintSpace, calc: &CalcTable) -> Vec<u8> {
    fn unit(x: U) -> u32 { x.raw() as u32 }
    fn sides(v: LayoutSides) -> [u32; 4] { [v.top,v.right,v.bottom,v.left].map(unit) }
    fn length(v: LengthValue) -> [u32; 5] {
        use LengthValue::*;
        match v {
            Auto => [0;5],
            Px(x) => [1,x.to_bits(),0,0,0],
            Percent(x) => [2,x.to_bits(),0,0,0],
            AuthoredPercent(x) => { let [a,b,c]=x.lb_words(); [3,0,a,b,c] },
            Calc(id) => [4,id.0,0,0,0],
            Keyword(k) => [5,k as u32,0,0,0],
        }
    }
    let [w,h]=s.aspect_ratio.map(AspectRatio::lb_bits).unwrap_or_default();
    let trimmed=s.trimmed_margins.iter().enumerate().fold(0u32,|m,(i,&t)|m|((t as u32)<<i));
    let mut words=[0u32;105];
    words[..9].copy_from_slice(&[s.writing.mode as u32,s.box_sizing as u32,s.aspect_ratio_content_box as u32,
        s.aspect_ratio.is_some() as u32,w,h,trimmed,s.overflow[0] as u32,s.overflow[1] as u32]);
    words[9..13].copy_from_slice(&sides(s.border));
    words[13..17].copy_from_slice(&sides(s.scrollbar_gutter));
    for a in 0..2 {
        if let Some((v,d))=sp.fixed[a] {
            words[17+3*a..20+3*a].copy_from_slice(&[1,unit(v),d.0 as u32]);
        }
        if let Some(v)=sp.percent_basis[a] {
            words[23+2*a..25+2*a].copy_from_slice(&[1,unit(v)]);
        }
        words[27+a]=sp.ignore_own_size[a] as u32;
        words[29+a]=sp.ignore_own_bounds[a] as u32;
        words[31+2*a..33+2*a].copy_from_slice(&match sp.available[a] {
            Available::Definite(x)=>[0,unit(x)],Available::MinContent=>[1,0],Available::MaxContent=>[2,0]
        });
    }
    for (slot,l) in words[35..].chunks_exact_mut(5).zip(s.padding.into_iter().chain(s.margin).chain(s.size).chain(s.min_size).chain(s.max_size)) {
        slot.copy_from_slice(&length(l));
    }
    let (compare,table)=calc.lb_rows();
    let mut bytes=Vec::with_capacity(428+32*table.len());
    bytes.extend_from_slice(words.map(u32::to_le_bytes).as_flattened());
    bytes.extend_from_slice(&(compare as u64).to_le_bytes());
    for row in table {
        let [lo,hi,ex]=row.percent.lb_words();
        let values=[row.px.to_bits(),row.fraction.to_bits(),u64::from(lo)|(u64::from(hi)<<32),u64::from(ex)];
        bytes.extend_from_slice(values.map(u64::to_le_bytes).as_flattened());
    }
    bytes
}
