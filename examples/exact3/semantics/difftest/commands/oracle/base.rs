fn dt_base(args:&[String])->Result<Option<String>,String>{
    let mut base=None;
    let mut pending=0;
    for a in args {
        // The only keyword is six bytes. Preserve a seventh to distinguish
        // longer tokens. The selected revision and errors use the whole string.
        let token=&a.as_bytes()[..a.len().min(7)];
        match crate::dt_ffi::dt_quick_base(token,false,&mut pending).unwrap() {
            0=>{},
            1=>base=Some(a.clone()),
            2=>return Err(format!("unknown argument {a}")),
            _=>unreachable!(),
        }
    }
    match crate::dt_ffi::dt_quick_base(&[],true,&mut pending).unwrap() {
        0=>Ok(base),
        3=>Err("--base needs a revision".into()),
        _=>unreachable!(),
    }
}
