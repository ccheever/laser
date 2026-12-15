fn fold_words(f:u32,tags:[u32;3],s:&str,t:&str,x:u64,y:u64)->([u64;2],String) {
    let mut dst=vec![0;64];
    let mut scalar=[0;2];
    loop {
        let n=lower_abi::web_lower_fold(f,tags[0],tags[1],tags[2],s.as_bytes(),t.as_bytes(),x,y,&mut scalar,&mut dst).unwrap();
        if n == -1 {dst.resize(dst.len()*2,0);continue}
        dst.truncate(usize::try_from(n).unwrap());
        return (scalar,String::from_utf8(dst).unwrap())
    }
}
