fn i_input(tree:&dyn LayoutTree, info:&NodeInfo<'_>, s:&BoxStyle, space:&ConstraintSpace,
    kids:&[NodeKey],sole:Option<NodeKey>,abs:usize)->Vec<u32>{
    let c=tree.calc_table();
    let mut d=container_words(s,space,c).to_vec();
    d.extend([(space.available[0]==Available::MaxContent) as u32,(info.deps.percentage[0]!=0) as u32,
        (info.deps.calc[0]!=0) as u32,sole.is_some() as u32,abs as u32,kids.len() as u32]);
    for &ch in kids{
        let cs=tree.style(ch);
        d.extend([cs.display as u32,cs.position as u32,len_words(cs.flex_basis)[0]]);
    }
    d.extend(calc_words(c));d
}
fn i_metric_words(m:&ContainerMetrics)->[u32;28]{
    let mut q=[0;28];
    q[0]=1;q[1]=m.a as u32;
    q[2..6].copy_from_slice(&m.c_pad.map(|v|v.raw() as u32));
    q[6..8].copy_from_slice(&m.c_edges.map(|v|v.raw() as u32));
    q[8..10].copy_from_slice(&m.c_min.map(|v|v.raw() as u32));
    q[10..12].copy_from_slice(&m.c_max.map(raw));
    q[12]=bits(m.c_max.map(|v|v.is_some()));
    q[13..15].copy_from_slice(&m.c_inner.map(raw));
    q[15]=bits(m.c_inner.map(|v|v.is_some()));q[16]=bits(m.c_definite);
    q[17]=raw(m.fit_offer);q[18]=m.fit_offer.is_some() as u32;q[19]=m.col_max_content as u32;
    q[20..22].copy_from_slice(&m.c_gap.map(|v|v.raw() as u32));
    q[22..24].copy_from_slice(&m.item_basis.map(raw));
    q[24]=bits(m.item_basis.map(|v|v.is_some()));q[25]=m.sole_flex.is_some() as u32;
    q[26]=m.abs_count as u32;q[27]=m.b as u32;q
}

fn i_child(ch:NodeKey,info:&NodeInfo<'_>,s:&BoxStyle,m:&ContainerMetrics,calc:&CalcTable)->Vec<u32>{
    let cs=info.style;
    let mut d=style_words(cs,m.item_basis,m.item_basis[0],calc,false).to_vec();
    d.extend(i_metric_words(m));
    d.extend([ch.index,ch.generation,cs.position as u32,s.align_items as u32,cs.align_self as u32,
        s.flex_wrap as u32,cs.flex_grow.to_bits(),cs.flex_shrink.to_bits(),
        (!info.children.is_empty()) as u32,0,(m.sole_flex==Some(ch)) as u32,cs.flex_outset.is_some() as u32]);
    d.extend(len_words(cs.flex_basis));
    d.extend(calc_words(calc));d
}
fn i_opt(v:Option<U>)->u32{v.map_or(i32::MIN as u32,|x|x.raw() as u32)}
fn i_natural(it:&SimpleItem,m:&ContainerMetrics,cs:&BoxStyle,deps:&SubtreeDeps,
    base:Option<U>,auto:bool,sole:bool,min:U)->Vec<u32>{
    let mut d=support::i_pack(it);d[37]=min.raw() as u32;
    d.extend(i_metric_words(m));
    let a=m.a;
    d.extend([i_opt(base),auto as u32,sole as u32,cs.display as u32,len_words(cs.size[a])[0],
        len_words(cs.min_size[a])[0],cs.min_size[a].is_zero_px() as u32,len_words(cs.max_size[a])[0]]);
    for j in 0..2{d.push((deps.percentage[j]!=0||deps.calc[j]!=0) as u32);}
    d.push(2);d.resize(119,0);d
}
fn i_loan(it:&SimpleItem,sz:[U;2],ov:LayoutRect,bl:Baselines,pr:HeightProof,empty:bool)->[u32;15]{
    [sz[0].raw() as u32,sz[1].raw() as u32,ov.x.raw() as u32,ov.y.raw() as u32,ov.width.raw() as u32,ov.height.raw() as u32,
     bl.first.is_some() as u32,raw(bl.first),bl.last.is_some() as u32,raw(bl.last),pr as u32,empty as u32,
     it.obs_flags as u32,it.obs_serial as u32,(it.obs_serial>>32) as u32]
}
fn i_wide(v:i64)->[u32;2]{[v as u32,(v>>32) as u32]}
fn i_read(d:&[u32])->i64{(d[0] as u64|(d[1] as u64)<<32) as i64}
fn i_pass(op:u32,m:&ContainerMetrics,line:Option<&SimpleLine>,it:Option<&SimpleItem>,x:u32,sum:i64)->[u32;117]{
    let mut d=[0;117];
    if let Some(l)=line{d[..19].copy_from_slice(&support::i_line(l));}
    d[19]=op;d[20..48].copy_from_slice(&i_metric_words(m));
    if let Some(t)=it{d[48..108].copy_from_slice(&support::i_pack(t));}
    d[108]=x;d[109..111].copy_from_slice(&i_wide(sum));d
}
fn i_pack_pass(m:&ContainerMetrics,l:&SimpleLine,used:U,cursor:i64,sum:i64,s:&BoxStyle,li:usize,n:usize,single:bool)->[u32;117]{
    let mut d=i_pass(14,m,Some(l),None,used.raw() as u32,cursor);
    d[111..113].copy_from_slice(&i_wide(sum));
    d[113..].copy_from_slice(&[s.align_content as u32,li as u32,n as u32,single as u32]);d
}

fn i_cross(tree:&dyn LayoutTree,it:&SimpleItem,m:&ContainerMetrics,has:bool,line:Option<U>)->Vec<u32>{
    let mut d=support::i_pack(it);d.extend(i_metric_words(m));
    let cs=tree.style(it.node);let [w,h]=cs.aspect_ratio.map(AspectRatio::fx_words).unwrap_or_default();
    let dep=tree.deps(it.node);
    d.extend([has as u32,w,h,cs.aspect_ratio.is_some() as u32,(cs.box_sizing==BoxSizing::ContentBox||cs.aspect_ratio_content_box) as u32,
        (dep.percentage[m.b]!=0||dep.calc[m.b]!=0) as u32,raw(line),line.is_some() as u32,2]);
    d.resize(173,0);d
}
fn i_totals(c:U,bl:Option<U>,descent:U,used:i64,sum:i64)->[u32;8]{
    let [x,y]=i_wide(used);let [z,w]=i_wide(sum);
    [c.raw() as u32,bl.is_some() as u32,raw(bl),descent.raw() as u32,x,y,z,w]
}
fn i_acc(it:Option<&SimpleItem>,m:&ContainerMetrics,totals:[u32;8],li:usize)->Vec<u32>{
    let mut d=it.map(support::i_pack).unwrap_or_else(||vec![0;60]);
    d.push(m.a as u32);d.extend(totals);d.extend([it.is_none() as u32,li as u32,m.c_gap[m.b].raw() as u32,0]);d
}
fn i_place(it:&SimpleItem,m:&ContainerMetrics,line:&SimpleLine,idx:usize,cursor:i64,auto:usize,s:&BoxStyle,
    inner:[U;2],cs:&BoxStyle,calc:&CalcTable)->Vec<u32>{
    let mut d=support::i_pack(it);
    d.extend(i_metric_words(m));d.extend(support::i_line(line));d.push(idx as u32);
    d.extend(i_wide(cursor));d.extend([auto as u32,s.justify_content as u32,inner[0].raw() as u32,inner[1].raw() as u32]);
    d.extend([m.c_border.top,m.c_border.right,m.c_border.bottom,m.c_border.left].map(|x|x.raw() as u32));
    d.extend([cs.position as u32,calc.fx_entries().1 as u32]);
    for value in cs.inset{d.extend(len_words(value));}
    d.push((s.flex_wrap==FlexWrap::Nowrap) as u32);
    d.extend(calc_words(calc));d
}
fn i_rect(r:LayoutRect)->[u32;4]{[r.x,r.y,r.width,r.height].map(|x|x.raw() as u32)}
fn i_bounds(b:&ScrollContent)->[u32;8]{
    let v=b.fx_bounds();
    core::array::from_fn(|j|(v[j/2]>>(32*(j%2))) as u32)
}
fn i_bl(bl:Baselines)->[u32;4]{[bl.first.is_some() as u32,raw(bl.first),bl.last.is_some() as u32,raw(bl.last)]}
fn i_include(s:&BoxStyle,calc:&CalcTable,m:&ContainerMetrics,size:LayoutSize,bounds:&ScrollContent,it:&SimpleItem,
    ov:LayoutRect,offset:LayoutPoint,w:U,h:U,y:U,child:Baselines,li:usize,num:usize,
    bl:Baselines,first:bool,last:bool,proved:bool,proof:HeightProof)->Vec<u32>{
    let mut d=style_words(s,[None;2],None,calc,false)[..24].to_vec();
    d.extend(m.c_pad.map(|x|x.raw() as u32));d.extend([size.width.raw() as u32,size.height.raw() as u32]);
    d.extend(i_bounds(bounds));d.extend(it.margin.map(|x|x.raw() as u32));
    d.extend(i_rect(ov));d.extend([offset.x,offset.y,w,h,y].map(|x|x.raw() as u32));
    d.extend(i_bl(child));d.extend([it.align as u32,it.auto_margin as u32,m.a as u32,li as u32,num as u32]);
    d.extend(i_bl(bl));d.extend([first as u32,last as u32,proved as u32,proof as u32]);d
}
fn i_publish(s:&BoxStyle,calc:&CalcTable,m:&ContainerMetrics,inner:[U;2],n:usize,
    recording:bool,keep:Option<u64>,key:bool,proved:bool,bookmark:bool,kids:usize,bounds:&ScrollContent)->Vec<u32>{
    let mut d=style_words(s,[None;2],None,calc,false)[..24].to_vec();d.extend(i_metric_words(m));
    d.extend(inner.map(|x|x.raw() as u32));d.extend([n as u32,recording as u32,keep.is_some() as u32,key as u32,
        proved as u32,bookmark as u32,kids as u32]);d.extend(i_bounds(bounds));d
}
