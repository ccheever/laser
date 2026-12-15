fn drawn(pattern:&str,white_space:WhiteSpace)->Node{
    let mut arena=vec![0;64+40*pattern.len()];
    let mut output=vec![0;64+28*pattern.len()];
    let n=crate::lc::lc_position_draw(pattern.as_bytes(),white_space as u32,&mut arena,&mut output).unwrap();
    crate::lc_generator::read(&output[..usize::try_from(n).unwrap()], &mut 0)
}

fn stored_pattern(index:u32)->String{
    let mut output=[0u8;32];
    let n=crate::lc::lc_position_pattern(index,&mut output).unwrap();
    String::from_utf8(output[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}
