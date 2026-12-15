fn grid_tag(g: GridAlignment) -> u32 {
    use GridAlignment::*;
    match g {
        Standard(a) => a as u32,
        Safe(a) => a as u32 + 16,
        SelfStart { safe } => 10 + 16 * safe as u32,
        SelfEnd { safe } => 11 + 16 * safe as u32,
        Left { safe } => 12 + 16 * safe as u32,
        Right { safe } => 13 + 16 * safe as u32,
    }
}
fn justify_tag(j: Option<(Justify, bool)>) -> u32 {
    j.map_or(0, |(a,b)| 1 + a as u32 + 4 * b as u32)
}
fn unpack_justify(tag: u32) -> Option<(Justify,bool)> {
    Some((match tag%4 {
        0 => return None,
        1 => Justify::Start,
        2 => Justify::Center,
        _ => Justify::End,
    },tag>=4))
}
fn align_args(op:u32, c:&BoxStyle, p:&BoxStyle) -> [u32;12] {
    [op,grid_tag(c.grid_item.justify_self),grid_tag(p.grid_container.justify_items),
     grid_tag(c.grid_item.align_self),c.position as u32,c.float as u32,
     c.writing.mode as u32,c.writing.direction as u32,p.writing.mode as u32,
     p.writing.direction as u32,0,0]
}
fn offset_args(j:(Justify,bool),start:U,spare:U)->[u32;12] {
    [3,justify_tag(Some(j)),start.raw() as u32,spare.raw() as u32,0,0,0,0,0,0,0,0]
}
fn aligned_args(s:&BoxStyle,text:&TextStyle,j:Option<(Justify,bool)>)->[u32;12] {
    [4,0,0,grid_tag(s.grid_item.align_self),0,0,0,0,0,0,justify_tag(j),text.text_align as u32]
}
