fn section_loan<'a>(r:&mut Reader<'a>)->Result<&'a [u8],DecodeError> {
    let at=r.position();
    let rest=r.rest();
    let (a,b)=rest.split_at(rest.len().min(u32::MAX as usize));
    let s=crate::ks::gc_saves_stream(at as u64,(at+rest.len()) as u64,a,&b[..b.len().min(4)]).unwrap();
    match s.code {
        0=>{r.take(4)?;r.take(s.size as usize)}
        2=>Err(DecodeError::End{at:s.error as usize}),
        3=>{r.take(4)?;Err(DecodeError::Invalid{at:s.error as usize,what:"a length within the bytes"})}
        _=>unreachable!("two loans cover a u32 section plus its prefix")
    }
}

fn section_emit(w:&mut Writer,raw:&[u8]) {
    let mut prefix=[0;4];
    let mut body=Scratch::<u8,128>::new(raw.len());
    let _=save_count(raw.len());
    let cursor=crate::ks::gc_saves_emit(w.as_bytes().len() as u64,raw,&mut prefix,&mut body).unwrap();
    assert_eq!(cursor.code,0);
    w.raw(&prefix);
    w.raw(&body[..cursor.done as usize]);
}

fn argument_rows(src:&[u8], version:u32)->Scratch<crate::ks::GcPendingRow,8> {
    let mut rows=Scratch::new(8);
    loop {
        let n=crate::ks::gc_saves_arguments(src,version,cfg!(exact_game_two_contacts),&mut rows).unwrap();
        assert_ne!(n,u32::MAX,"validated pending batch");
        if n as usize<=rows.len() {rows.size=n as usize;return rows}
        rows=Scratch::new(n as usize);
    }
}
