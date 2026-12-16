fn field_matches(rows:&[u32],root:u32,evidence:u32,prop:u32,spans:&[u32],text:&str)->bool {
    match lower_abi::web_lower_field_matches(rows,root,evidence,prop,spans,text.as_bytes()).unwrap() {
        1=>true,
        0=>false,
        _=>panic!("invalid alternative tree")
    }
}
fn expansion(nodes:&mut [u32],roots:&[u32],spans:&[u32],text:&str)->(usize,Vec<u32>,Vec<u32>) {
    let mut events=vec![0;128];
    let mut tape=vec![0;roots.len()*64];
    let count=lower_abi::web_lower_expand(nodes,roots,spans,text.as_bytes(),&mut tape,&mut events).unwrap();
    events.truncate(1+events[0] as usize);
    (usize::try_from(count).unwrap(),tape,events)
}
fn choice_bits(printed:u32,yes:u32,no:u32,taken:u32,bounded:bool)->u32 {
    lower_abi::web_lower_choice(printed,yes,no,taken,bounded).unwrap()
}
