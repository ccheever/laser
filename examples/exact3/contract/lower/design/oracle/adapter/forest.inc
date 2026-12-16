fn design_walk(nodes: &[Node], elements: bool) -> impl Iterator<Item=&Node> {
    let (data,items)=design_forest(nodes);
    let mut dst=vec![0;items.len()];
    let n=crate::ffi::cl_theme_view_walk(1,&data,elements,&mut dst).unwrap();
    assert_ne!(n,u32::MAX);
    dst.truncate(n as usize);
    dst.into_iter().map(move |id|items[id as usize].unwrap())
}

fn design_class<'s>(attrs:&[Attr],style:&dyn Fn(&str)->Option<&'s [Attr]>,
    unwritten:&[(StyleId,Expr)]) -> Result<Option<(String,Vec<Attr>)>,crate::LowerError> {
    if let Some(Expr::Ident(name,_))=attrs.iter().find(|a|a.name=="class").map(|a|&a.value) {
        if let Some(rows)=style(name) {
            let (ids,_)=super::design_packet::keys(rows.iter().chain(attrs).map(|a|(a.name.as_str(),0)));
            let n=rows.len();
            let mut dst=vec![0;n];
            let count=crate::ffi::cl_theme_class_rows(1,&ids[..n],&ids[n..],&mut vec![0;n],
                &mut vec![0;4*n],&mut vec![0;n],&mut dst).unwrap();
            assert_ne!(count,u32::MAX);
            return Ok(Some((name.clone(),dst[..count as usize].iter().map(|&i| rows[i as usize].clone()).collect())));
        }
    }
    crate::class::rows(attrs,style,unwritten)
}
