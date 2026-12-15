// Copy layout API replies. A present unit can have any signed raw value.
fn gd_line_words(v: GridLine) -> [u32;2] {
    match v { GridLine::Auto => [0,0], GridLine::Line(x) => [1,x as u32], GridLine::Span(n) => [2,n] }
}

fn gd_column_input(col: [GridLine;2], row: [GridLine;2], n: usize) -> [u32;9] {
    let [[a,b],[c,d]]=col.map(gd_line_words);
    let [[e,f],[g,h]]=row.map(gd_line_words);
    [a,b,c,d,e,f,g,h,n.try_into().unwrap()]
}

fn gd_edge_input(edges: &[LengthValue;4]) -> [u32;4] {
    edges.map(|v| match v { LengthValue::Px(x) => x.to_bits(), _ => u32::MAX })
}

fn gd_length(v: LengthValue, basis: Option<LayoutUnit>, calc: &CalcTable) -> [u32;2] {
    match resolve_length(v,basis,calc) {
        Ok(None) => [0,0], Ok(Some(x)) => [1,x.raw() as u32], Err(_) => [2,0]
    }
}

fn gd_box_input(s: &BoxStyle, space: &ConstraintSpace, calc: &CalcTable,
                ratio: [u32;2], fit: bool) -> ([u32;33],LayoutSides) {
    let mut v=[0;33];
    let pad=resolve_nonneg_edges(&s.padding,space.percent_basis[0],calc);
    v[0]=s.box_sizing as u32;
    v[1]=pad.is_err() as u32 | ((s.aspect_ratio.is_some() as u32)<<1)
        | (((s.ratio_box_sizing()==BoxSizing::ContentBox) as u32)<<2)
        | ((fit as u32)<<3) | (((s.leaf_sizing==LeafSizing::BlockText) as u32)<<4)
        | (((s.float!=FloatSide::None) as u32)<<5);
    v[2..4].copy_from_slice(&ratio);
    let pad=pad.unwrap_or_default();
    v[4..8].copy_from_slice(&pad.map(|x|x.raw() as u32));
    let b=s.padding_edge_inset();
    v[8..12].copy_from_slice(&[b.top,b.right,b.bottom,b.left].map(|x|x.raw() as u32));
    if let Available::Definite(x)=space.available[0] {v[12]=1;v[13]=x.raw() as u32;}
    for i in 0..2 {
        let off=14+i*9;
        v[off]=space.ignore_own_bounds[i] as u32 | ((space.ignore_own_size[i] as u32)<<1)
            | (((s.min_size[i]!=LengthValue::Auto) as u32)<<4)
            | ((s.min_size[i].is_zero_px() as u32)<<5);
        if let Some((x,d))=space.fixed[i] {
            v[off]|=4 | ((d.0 as u32)<<3);
            v[off+8]=x.raw() as u32;
        }
        for (j,value) in [s.min_size[i],s.max_size[i],s.size[i]].into_iter().enumerate() {
            let p=off+1+j*2;
            v[p..p+2].copy_from_slice(&gd_length(value,space.percent_basis[i],calc));
        }
        v[off+7]=s.gutter_extent(i).raw() as u32;
    }
    v[32]=box_edges(s,space.percent_basis[0],calc).unwrap_or_default()[0].raw() as u32;
    (v,sides(pad))
}
