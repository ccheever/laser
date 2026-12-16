fn message_packet(op:u32,value:&str,extra:Option<&str>)->super::Pack {
    let mut p=super::Pack::default();
    p.word(op);
    p.string(value);
    p.opt(extra);
    p
}
fn wording(op:u32,value:&str,extra:Option<&str>)->String {
    super::project(message_packet(op,value,extra),cli_k::cli_symbol_message)
}
