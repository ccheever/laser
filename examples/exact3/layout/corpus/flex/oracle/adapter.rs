fn ordinal(i:usize)->i32{i32::try_from(i).unwrap_or(-1)}
fn control(axes:[usize;4],h:&[i32],rows:Vec<i32>)->C{
    let mut v=vec![0;33+4*rows.len()];
    let code=crate::lc::lc_flex_draw(h,&rows,&mut v).unwrap();
    let size=match code{
        -3=>panic!("index out of bounds: the len is 4 but the index is {}",axes[0]),
        -4=>panic!("index out of bounds: the len is 3 but the index is {}",axes[1]),
        -5=>panic!("index out of bounds: the len is 6 but the index is {}",axes[2]),
        -6=>panic!("index out of bounds: the len is 7 but the index is {}",axes[3]),
        n=>usize::try_from(n).unwrap(),
    };
    let mut root:Option<C>=None;
    let mut node=C::div();
    for row in v[..size].chunks_exact(3){
        let (kind,t,a)=(row[0],row[1],row[2]);
        match kind{
            -1=>{
                if let Some(r)=&mut root{r.parts.push(super::Part::Box(node));}else{root=Some(node);}
                node=C::div();
            }
            -2=>node.extra.push(Extra::FlexFactor(t!=0,f32::from_bits(a as u32))),
            -3=>node.extra.push(Extra::Wide(["width","height","min-width","min-height","max-width","max-height","flex-basis"][t as usize],a)),
            _=>node.properties.push(crate::lc_generator::unpack(kind,t,a,0,&[])),
        }
    }
    root.unwrap()
}
fn edge((dir,main,items):Edge)->C{
    let rows=items.into_iter().flat_map(|(b,p,g,s,min,max)|[b,p.into(),g.to_bits() as i32,s.to_bits() as i32,min,max]).collect();
    control([dir,0,0,0],&[ordinal(dir),main],rows)
}
fn document((dir,wrap,rtl,main,cross,gap,line_gap,justify,align,items):Draw)->C{
    let rows=items.into_iter().flat_map(|(b,g,s,min,max,c)|[b.into(),g.to_bits() as i32,s.to_bits() as i32,min.into(),max.into(),c.into()]).collect();
    control([dir,wrap,justify,align],&[ordinal(dir),ordinal(wrap),rtl.into(),main.into(),cross.into(),gap.into(),line_gap.into(),ordinal(justify),ordinal(align)],rows)
}
