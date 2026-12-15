    let mut inline=vec![0;path.len()/2];
    let supplied=match st_k::st_inline(path.as_bytes(),&mut inline).unwrap(){
        -1=>None,
        -2=>Some(Err(std::io::Error::other("description bytes must be hexadecimal"))),
        len=>{inline.truncate(usize::try_from(len).unwrap());Some(Ok(inline))}
    };
