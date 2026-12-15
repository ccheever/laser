fn ftrace(input:&[u32],answer:&[u32]){
    let mut r=[0;24];r[..input.len()].copy_from_slice(input);
    let mut d=[0;16];d[..answer.len()].copy_from_slice(answer);
    lb_native::record_packet(&r,&d);
}
fn trace_basis(f:&MeasuredBlockFrame,b:[Option<U>;2]){
    ftrace(&basis_args(f),&[b[0].is_some() as u32,fo(b[0]),b[1].is_some() as u32,fo(b[1]),f.column_content() as u32])
}
fn trace_end(r:&[u32],end:LayoutSum,f:&MeasuredBlockFrame,free:U){
    let has=(f.separate||!f.metrics.can_collapse_end()||f.cleared_end_margin)&&!f.adjoins;
    let scroll=has&&f.pending!=MarginStrut::default()&&f.scroll_content().is_some();
    let pad=U::from_raw(r[13] as i32);
    let v=if scroll{f.cursor.add_unit(sum(f.pending)).add_unit(pad).raw()}else{0};
    let h=end.sub_unit(f.metrics.start.y).saturate_to_unit();
    ftrace(r,&[fw(h),scroll as u32,v as u32,(v>>32) as u32]);
    ftrace(&[15,fw(f.height),fw(f.metrics.edges[1]),fw(h)],&[fw(free)]);
}
fn trace_advance(r:&[u32],f:&MeasuredBlockFrame){
    if r[2]==0{
        let action=match r[1]{12 if r[5]==0=>14,n=>n};
        ftrace(r,&[action]);
    }else{
        let rest=f.extras.as_deref().and_then(|e|e.bubbles.front()).map_or(0,|v|v.index);
        ftrace(r,&[13,rest as u32,(rest==0) as u32])
    }
}
fn pool_row(f:&MeasuredBlockFrame)->[u32;10]{
    [27,1,f.justify.is_some() as u32,f.export_all_oof as u32,f.shape_bands.is_some() as u32,
        f.inline.is_some() as u32,f.follows.is_some() as u32,f.font_services.is_some() as u32,
        f.child.is_some() as u32,omitted_code(f)]
}
