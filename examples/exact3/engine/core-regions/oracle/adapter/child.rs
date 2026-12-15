fn child_path(prefix:&str, position:u32)->String{
    let mut out=vec![0;prefix.len()+4];
    loop {
        let n=regions_k::ffi::cr_child_path(prefix.as_bytes(),position,&mut out).unwrap() as usize;
        if n<=out.len(){out.truncate(n);return String::from_utf8(out).unwrap()}
        out.resize(n,0);
    }
}
