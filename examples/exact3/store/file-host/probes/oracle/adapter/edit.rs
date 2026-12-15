fn parse_edit(text:&str)->Option<Edit> {
    let mut fields=[0u64;3];
    let mut state=0u32;
    for symbol in text.bytes().map(u32::from).chain(std::iter::once(256)) {
        let i=usize::min((state/3) as usize,2);
        let step=|number| CALL;
        let next=step(false) as u32;
        match next {
            2|5|8 => fields[i]=step(true),
            10 => return Some(Edit {key:fields[0] as u32,value:None}),
            11 => return Some(Edit {key:fields[0] as u32,value:Some((fields[1] as usize,fields[2]))}),
            12 => return None,
            _ => (),
        }
        state=next;
    }
    unreachable!()
}
