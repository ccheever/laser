let leaves=self.levels.first().map_or(&[][..],|p|p.as_slice());
let mut c=[0;5];
let mut answer=0;
loop{
    let op=crate::k::sw_list_seek(&mut c,leaves.len() as u32,number,answer).unwrap();
    answer=match op{
        0=>return false,
        1=>leaves[c[3] as usize].first(),
        2=>leaves[c[4] as usize].items.len() as u32,
        3=>leaves[c[4] as usize].items[c[3] as usize].key(),
        4=>return true,
        _=>unreachable!()
    };
}
