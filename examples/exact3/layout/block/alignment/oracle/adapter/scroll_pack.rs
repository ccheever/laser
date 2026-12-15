fn lb_scroll_row(c:&ScrollContent,tag:u32)->[u32;32]{
    let mut r=[0;32];r[0]=tag;
    for (i,v) in c.bounds.iter().enumerate(){r[1+i*2]=*v as u32;r[2+i*2]=(*v>>32) as u32;}
    r
}
fn lb_finish_row(c:&ScrollContent,s:&BoxStyle,size:LayoutSize,reverse:[bool;2])->[u32;32]{
    let mut r=lb_scroll_row(c,3);
    let w=|v:U|v.raw() as u32;
    let words=|v:LayoutSides|[v.top,v.right,v.bottom,v.left].map(w);
    r[9..17].copy_from_slice(&[s.overflow[0] as u32,s.overflow[1] as u32,s.writing.mode as u32,s.box_sizing as u32,
        w(size.width),w(size.height),reverse[0] as u32,reverse[1] as u32]);
    r[17..21].copy_from_slice(&words(s.border));r[21..25].copy_from_slice(&words(s.scrollbar_gutter));r
}
