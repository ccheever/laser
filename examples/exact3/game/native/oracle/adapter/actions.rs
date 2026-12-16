fn parse_held_list(line:&str)->Vec<(Player,String)>{
    let raw=json_str(line,"held").unwrap_or_default();
    let mut row=gn::GnAction::default();
    let mut result=Vec::new();
    while gn::gn_action(raw.as_bytes(),&mut row).unwrap(){
        result.push((Player(u8::try_from(row.player).unwrap()),raw[row.start as usize..row.end as usize].into()));
    }
    result
}

fn format_held_list(held:&[(Player,String)])->String{
    let mut bytes=Vec::new();
    for (p,a) in held {
        let offset=bytes.len();
        bytes.resize(offset+5+a.len(),0);
        let n=gn::gn_action_text(p.0.into(),offset!=0,a.as_bytes(),&mut bytes[offset..]).unwrap();
        bytes.truncate(offset+n as usize);
    }
    String::from_utf8(bytes).unwrap()
}
