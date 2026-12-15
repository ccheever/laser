
fn aw_c_text(mut raw:&[u8])->bool {
    loop {
        let limit=crate::k::aw_chunk(raw.len() as u64).unwrap() as usize;
        let more=raw.len()>limit;
        let used=crate::k::aw_utf8_part(&raw[..limit+usize::from(more)],more).unwrap();
        if used<0 { return false; }
        if !more {return true;}
        raw=&raw[used as usize..];
    }
}

fn aw_message(code:u32)->String {
    let mut buf=[0;80];
    let n=crate::k::aw_mount_diagnostic(code,&mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}

fn aw_registered(mut a:&[u8],mut b:&[u8])->bool {
    let mut same=true;
    loop {
        match crate::k::aw_compare(a.len() as u64,b.len() as u64,same).unwrap() {
            0=>return false,
            1=>return true,
            2=>{
                let n=crate::k::aw_chunk(a.len() as u64).unwrap() as usize;
                same=crate::k::aw_mount_match(&a[..n],&b[..n]).unwrap();
                a=&a[n..];
                b=&b[n..];
            }
            _=>unreachable!(),
        }
    }
}

fn aw_find<'a>(rows:&'a [WorldRow],name:&str)->Option<&'a WorldRow> {
    let mut at=0;
    let mut same=false;
    loop {
        match crate::k::aw_lookup(rows.len() as u64,at as u64,same).unwrap() {
            0=>return None,
            1=>{same=aw_registered(name.as_bytes(),rows[at].surface.as_bytes());at+=1;}
            2=>return Some(&rows[at-1]),
            _=>unreachable!(),
        }
    }
}

fn aw_prefix_size(text:&[u8],cap:usize)->usize {
    let at=crate::k::aw_cut(text.len() as u64,cap as u64).unwrap() as usize;
    let n=crate::k::aw_drain((text.len()-at) as u64,4).unwrap() as usize;
    at+crate::k::aw_prefix(&text[at..at+n],(cap-at) as u64).unwrap() as usize
}
