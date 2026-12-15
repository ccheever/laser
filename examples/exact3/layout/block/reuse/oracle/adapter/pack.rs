use super::geometry::*;
use exact_layout::*;
#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;

pub(crate) type Reply=[u32;16];
pub(crate) fn w(x:U)->u32{x.raw() as u32}
pub(crate) fn opt(x:Option<U>)->u32{w(x.unwrap_or(Z))}
pub(crate) fn grid(a:GridAlignment)->u32{
    match a{GridAlignment::Standard(a)=>a as u32,_=>16}
}
pub(crate) fn kind(k:&QuestionKind)->u32{
    match k{QuestionKind::Layout(_)=>0,QuestionKind::Measure(_)=>1,QuestionKind::Intrinsic(_)=>2}
}
pub(crate) fn leaf_tag(x:LeafSizing)->u32{
    match x{LeafSizing::Intrinsic=>0,LeafSizing::Block{..}=>1,LeafSizing::BlockText=>2,
        LeafSizing::Replaced{..}=>3,LeafSizing::Button=>4}
}
pub(crate) fn container_row(m:&Metrics,s:&BoxStyle,p:&ConstraintSpace,separate:bool)->[u32;24]{
    [1,separate as u32,s.display as u32,s.writing.mode as u32,s.writing.direction as u32,
     s.aspect_ratio.is_some() as u32,s.columns.is_some() as u32,s.overflow[0] as u32,s.overflow[1] as u32,
     s.align_content as u32,grid(s.grid_container.justify_items),m.inner(0).is_some() as u32,
     m.grows[0] as u32,m.size[1].is_some() as u32,w(m.block_bounds()[1]),w(m.min[1]),w(m.edges[1]),
     p.fragmentainer.is_some() as u32,p.incoming_break.is_some() as u32,p.exclusions.is_some() as u32,
     p.clearance_floor.is_some() as u32,p.writing.mode as u32,p.writing.direction as u32,0]
}
pub(crate) fn style_row(op:u32,s:&BoxStyle)->[u32;40]{
    let mut r=[0;40];
    r[..22].copy_from_slice(&[op,s.display as u32,s.position as u32,s.float as u32,s.clear as u32,
      s.writing.mode as u32,s.writing.direction as u32,s.columns.is_some() as u32,grid(s.grid_item.justify_self),
      (s.margin[0]==LengthValue::Auto) as u32,(s.margin[1]==LengthValue::Auto) as u32,
      (s.margin[2]==LengthValue::Auto) as u32,(s.margin[3]==LengthValue::Auto) as u32,
      s.size[0].is_intrinsic_keyword() as u32,s.min_size[0].is_intrinsic_keyword() as u32,
      s.max_size[0].is_intrinsic_keyword() as u32,s.aspect_ratio.is_some() as u32,s.overflow[0] as u32,
      s.overflow[1] as u32,grid(s.grid_container.justify_items),s.align_content as u32,leaf_tag(s.leaf_sizing)]);
    r
}
pub(crate) fn info_row(op:u32,i:&NodeInfo<'_>,depth:u8,flex:bool,grid:bool,leaf:bool)->[u32;40]{
    let mut r=style_row(op,i.style);
    r[22..30].copy_from_slice(&[i.has_text as u32,i.has_leaf as u32,i.children.len() as u32,
        i.deps.nan_lengths as u32,depth as u32,flex as u32,grid as u32,leaf as u32]);r
}
pub(crate) fn placed_row(f:&Fragment,s:&BoxStyle,m:LayoutSides,x:U,width:U,left:U)->[u32;16]{
    let r=f.overflow_for_parent(s);
    [3,f.self_collapsing as u32,f.out_of_flow.len() as u32,f.provisional.is_some() as u32,
     f.proof as u32,f.exclusions_out.is_some() as u32,w(m.top),w(m.bottom),w(r.y),w(r.height),w(f.size.height),
     w(x),w(r.x),w(left),w(r.width),w(width)]
}
pub(crate) fn rect_row(a:LayoutRect,b:LayoutRect,p:LayoutPoint)->[u32;11]{
    [8,w(a.x),w(a.y),w(a.width),w(a.height),w(b.x),w(b.y),w(b.width),w(b.height),w(p.x),w(p.y)]
}
pub(crate) fn pre_row(prev:bool,b:&Budget,depth:u8,s:&ConstraintSpace)->[u32;10]{
    [11,prev as u32,b.remaining,depth as u32,s.fragmentainer.is_some() as u32,s.incoming_break.is_some() as u32,
        s.exclusions.is_some() as u32,s.clearance_floor.is_some() as u32,s.writing.mode as u32,s.writing.direction as u32]
}
pub(crate) fn parent_row(i:&NodeInfo<'_>,sp:&ConstraintSpace,text:bool)->[u32;40]{
    let mut r=info_row(12,i,0,false,false,false);
    r[30..34].copy_from_slice(&[text as u32,sp.fixed[0].is_some() as u32,matches!(sp.available[0],Available::Definite(_)) as u32,
        (i.style.size[0]==LengthValue::Auto) as u32]);r
}
pub(crate) fn prep_row(p:MarginStrut,m:LayoutSides,c:LayoutSum,width:U,sep:bool,leaf:bool)->[u32;12]{
    [19,w(p.positive),w(p.negative),w(m.top),w(m.left),w(m.right),c.raw() as u32,(c.raw()>>32) as u32,
        w(width),sep as u32,leaf as u32,w(m.bottom)]
}
pub(crate) fn offset_row(l:U,m:LayoutSides,b:U,s:MarginStrut,bfc:bool,off:Option<U>,adjoins:bool)->[u32;10]{
    [20,w(l),w(m.left),w(b),w(s.positive),w(s.negative),bfc as u32,off.is_some() as u32,opt(off),adjoins as u32]
}
pub(crate) fn advance_row(c:LayoutSum,y:U,b:U,h:U,end:MarginStrut,bottom:U,index:usize)->[u32;10]{
    [21,c.raw() as u32,(c.raw()>>32) as u32,w(y),w(b),w(h),w(end.positive),w(end.negative),w(bottom),index as u32]
}
pub(crate) fn finish_row(y:U,h:U,end:MarginStrut,m:U,start:U,sc:bool)->[u32;8]{
    [22,w(y),w(h),w(end.positive),w(end.negative),w(m),w(start),sc as u32]
}
pub(crate) fn dirty_row(first:Option<usize>,last:usize,i:usize,patched:bool,node:NodeKey,ch:NodeKey,old:Epoch,now:Epoch)->[u32;14]{
    [47,first.is_some() as u32,first.unwrap_or_default() as u32,last as u32,i as u32,patched as u32,
        node.index,node.generation,ch.index,ch.generation,old.0 as u32,(old.0>>32) as u32,now.0 as u32,(now.0>>32) as u32]
}
