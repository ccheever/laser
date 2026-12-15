pub(super) fn summary_style(s:&BoxStyle)->[u64;4] {
    let leaf:u64=match s.leaf_sizing {
        LeafSizing::Intrinsic=>0, LeafSizing::Block{..}=>1, LeafSizing::BlockText=>2,
        LeafSizing::Replaced{..}=>3, LeafSizing::Button=>4,
    };
    [(leaf<<32)|s.display as u64,
        s.overflow[0] as u64,s.overflow[1] as u64,s.writing.mode as u64]
}
pub(super) fn summary(f:&Fragment)->Vec<u64> {
    let raw=|x:LayoutUnit|x.raw() as u32 as u64;
    let s=f.size;
    let a=f.overflow;
    let p=f.padding;
    let b=f.border;
    let mut v=vec![f.index as u64,raw(s.width),raw(s.height),raw(a.x),raw(a.y),raw(a.width),raw(a.height),
        unit(f.baselines.first),unit(f.baselines.last),raw(p.top),raw(p.right),raw(p.bottom),raw(p.left),
        raw(b.top),raw(b.right),raw(b.bottom),raw(b.left),unit(f.bfc_block_offset),f.self_collapsing as u64,
        raw(f.end_margin_strut.positive),raw(f.end_margin_strut.negative),
        f.exclusions_out.map_or(0,|x|(1<<32)|x.0 as u64),f.break_token.map_or(0,|x|(1<<32)|x.0 as u64),f.proof as u64,
        f.provisional.is_some() as u64,f.provisional.unwrap_or_default().0];
    for o in &f.out_of_flow {
        v.extend([key(o.node),raw(o.static_position.x),raw(o.static_position.y),
            o.static_writing.mode as u64,o.static_writing.direction as u64,o.static_rect.is_some() as u64]);
        if let Some(r)=o.static_rect {v.extend([raw(r.size.width),raw(r.size.height),r.align[0] as u64,r.align[1] as u64]);}
        v.push(o.containing_block.is_some() as u64);
        if let Some(c)=o.containing_block {
            let r=c.padding_box;
            v.extend([raw(r.x),raw(r.y),raw(r.width),raw(r.height),c.writing.mode as u64,c.writing.direction as u64]);
        }
    }
    v
}
