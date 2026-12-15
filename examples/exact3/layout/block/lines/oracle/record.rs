fn trace(input:Input,values:&[u32]){
    let mut dst=[0;32];dst[..values.len()].copy_from_slice(values);lb_native::record_packet(&input,&dst);
}
fn started(a:Input,s:&LineOutput,f:&MeasuredBlockFrame){
    let sum=f.cursor.raw();
    trace(a,&[w(s.offset.x),w(s.line.height),w(s.line.baseline),w(s.inline_extent[0]),w(s.inline_extent[1]),
        w(f.width),sum as u32,(sum>>32) as u32,f.adjoins as u32,f.has_content as u32,f.cleared_end_margin as u32,(!s.line.empty_inline_line&&!s.placeholders) as u32,w(s.offset.x+s.line.origin),w(s.offset.y+s.line.block)]);
}
fn piece_result(a:Input,o:LayoutPoint,size:LayoutSize,padding:LayoutSides,border:LayoutSides,overflow:LayoutRect){
    let mut d=[0;32];
    d[..2].copy_from_slice(&point_words(o));d[2]=w(size.width);d[3]=w(size.height);
    d[4..8].copy_from_slice(&side_words(padding));d[8..12].copy_from_slice(&side_words(border));
    d[12..16].copy_from_slice(&overflow_words(overflow));trace(a,&d);
}
fn cut_records(lines:&[LineRecord],from:U,to:U,dy:U){
    for l in lines{
        let (cut,b)=original_cut(core::slice::from_ref(l),from,to,dy);
        let (y,height)=line_boxes(core::slice::from_ref(l))[0];
        let (x,width)=line_inline_extents(core::slice::from_ref(l))[0];
        trace(cut_input(l,from,to,dy),&[w(x),w(width),w(y),w(height),cut.len() as u32,w(cut.first().map_or(Z,|l|l.origin.y)),w(b.first.unwrap_or(Z))]);
    }
}
fn added(h:&mut LinesHash,r:&LineRecord,left:&mut usize,whole:bool)->bool{
    let [n,g,p]=h.lb_cursor();
    let a=form(&[10,n,g,p,r.glyphs.len() as u32,r.text_ranges.len() as u32,r.atomics.len() as u32,*left as u32,whole as u32]);
    let done=if whole{h.add_part(r,left)}else{h.add_glyphs(r,left);false};
    let [n,g,p]=h.lb_cursor();
    trace(a,&[n,g,p,*left as u32]);
    let (end_g,end_rest)=if done{(a[4],a[5]+a[6]+2)}else{(g,p)};
    let rg=|i:u32|i.saturating_sub(1).min(a[5]);
    let at=|i:u32|i.saturating_sub(a[5]+2);
    let mut request=a;request[0]=28;
    trace(request,&[a[2],end_g,rg(a[3]),rg(end_rest),at(a[3]),at(end_rest)]);
    done
}
