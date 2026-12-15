    let name=format!("{}{name}", exact_game_core::development::PREFIX);
    let mut buf=vec![0;64+6*name.len()+2*checked.bytes.len()];
    let n=st_k::st_command_reply(name.as_bytes(),variant.tag,&checked.bytes,&mut buf).unwrap();
    buf.truncate(usize::try_from(n).unwrap());
    String::from_utf8(buf).unwrap()
}
