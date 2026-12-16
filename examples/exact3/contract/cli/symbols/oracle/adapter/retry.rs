fn retry_packet(candidate:bool,routes:bool,error:&contract_types::TypeError,again:Option<&contract_types::TypeError>)->super::Pack {
    let mut p=super::Pack::default();
    p.word(candidate as u32);
    p.word(routes as u32);
    p.word(again.is_some() as u32);
    for e in std::iter::once(error).chain(again) {
        p.string(e.id);
        p.string(&e.message);
        p.span(e.span);
    }
    p
}
