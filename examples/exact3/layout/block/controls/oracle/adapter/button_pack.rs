fn config_row(s:&BoxStyle)->[u32;3]{[0,s.display as u32,ct_leaf(s.leaf_sizing)]}
fn fit_row(s:&BoxStyle,parent:Option<Display>)->[u32;6]{
    [1,s.display as u32,(s.size[0]==LengthValue::Auto) as u32,s.float as u32,s.position as u32,parent.map_or(99,|v|v as u32)]
}
fn first_row(k:&QuestionKind,fits:bool)->[u32;6]{
    let s=ct_space(k);
    [2,ct_tag(k),fits as u32,s.is_some_and(|v|v.fragmentainer.is_some()) as u32,
        s.is_some_and(|v|v.fixed[0].is_some()) as u32,s.is_some_and(|v|matches!(v.available[0],Available::Definite(_))) as u32]
}
fn fitted_row(k:&QuestionKind,w:&[LayoutUnit])->[u32;7]{
    let offer=ct_space(k).and_then(|s|match s.available[0]{Available::Definite(x)=>Some(x),_=>None});
    [3,ct_tag(k),offer.is_some() as u32,ct_optional(offer),w.len() as u32,ct_optional(w.first().copied()),ct_optional(w.get(1).copied())]
}
fn button_row(p:&Pass,k:&QuestionKind,f:&Fragment)->[u32;10]{
    let row=fitted_row(k,&[]);
    [4,match p{Pass::Final=>0,Pass::Measure(Available::MaxContent)=>1,_=>2},row[2],row[3],ct_raw(f.size.width),
        f.baselines.first.is_some() as u32,f.baselines.last.is_some() as u32,ct_raw(f.size.height),ct_raw(f.padding.bottom),ct_raw(f.border.bottom)]
}
