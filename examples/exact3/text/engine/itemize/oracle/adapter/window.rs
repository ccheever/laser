    let (points,origin):(Vec<u32>,u32)=bounds.as_ref().map(|(points,base)|
        (points.iter().map(|&p|p.try_into().unwrap()).collect(),(*base).try_into().unwrap())).unwrap_or_default();
    let mut cell_cursor = cells.start;
    let mut at = 0;
    while at < text.len() {
        let packed=engine_k::te_window(&points,origin,at as u32,text.len().try_into().unwrap(),limit as u32,text[at..].chars().next().unwrap().len_utf8() as u32).unwrap();
        if packed==0{return Err(exact_layout::LayoutRefusal::Leaf(exact_layout::LeafFailure::Unavailable))}
        let (target_end,next)=(packed as u32 as usize,(packed>>32)as usize);
