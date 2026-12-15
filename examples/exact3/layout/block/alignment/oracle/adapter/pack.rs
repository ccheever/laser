type Row=[u32;32];
type Reply=[u32;16];
fn word(u:U)->u32{u.raw() as u32}
fn row(words:&[u32])->Row{let mut r=[0;32];r[..words.len()].copy_from_slice(words);r}
fn step_row(s:&Alignment,f:&MeasuredBlockFrame)->Row{
    let list=f.extras.as_deref().map(|e|&e.pending_oof);
    let pending=list.and_then(|v|v.get(s.positioned));
    let containing=pending.and_then(|v|v.containing_block.as_ref());
    row(&[2,word(s.shift),s.child as u32,f.children.len() as u32,s.positioned as u32,list.map_or(0,|a|a.len() as u32),
        f.children.get(s.child).map_or(0,|p|word(p.offset.y)),pending.map_or(0,|p|word(p.static_position.y)),
        containing.map_or(0,|cb|word(cb.padding_box.y)),0,containing.is_some() as u32,f.lines.is_some() as u32,
        f.baselines.first.is_some() as u32,word(f.baselines.first.unwrap_or(Z)),f.baselines.last.is_some() as u32,
        word(f.baselines.last.unwrap_or(Z)),word(f.overflow.y),word(f.overflow.height),f.scroll_content().is_some() as u32])
}
