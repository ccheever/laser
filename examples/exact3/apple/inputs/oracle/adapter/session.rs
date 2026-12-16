pub fn source(bytes:&[u8],start:u32,count:u32)->Option<&str>{
    crate::k::ai_image(bytes,start,count).unwrap().then(||{
        let i=usize::try_from(start).unwrap();
        std::str::from_utf8(&bytes[i..i+usize::try_from(count).unwrap()]).unwrap()
    })
}

#[cfg(not(any(exact_apple_canvas,exact_core_product)))]
pub fn select(links:&mut crate::captured::ArchiveRegistry,action:u32) {
    let old=(u32::from(links.lists)<<4)|(u32::from(links.list_seek)<<5);
    let flags=crate::json_k::apple_links_select(old,action,false).unwrap();
    links.lists=flags&16!=0;
    links.list_seek=flags&32!=0;
    #[cfg(not(target_os="android"))]
    if flags&512!=0 {links.row_pairs=Some(exact_apple_session::default_row_pairs())}
}

// Engine API's K implementation returns a fixed-width observation and
// writes into the maximum two formatted f64 values plus the separator.
pub fn scroll(session:u64,generation:u32,target:exact_scene::Target,offset:f64,
              maximum:f64,completed:bool)->(exact_engine_api::Observation,Vec<u8>) {
    let mut header=[0;10];
    let mut value=vec![0;701];
    let status=crate::json_k::ea_scroll(session,generation,target.revision,target.node,
                target.generation,offset.to_bits(),maximum.to_bits(),completed,&mut value,&mut header).unwrap();
    assert_eq!(status,0);
    let record=exact_engine_api::Observation {
        session:header[0], revision:header[1], generation:u32::try_from(header[2]).unwrap(),
        node:u32::try_from(header[3]).unwrap(), node_generation:u32::try_from(header[4]).unwrap(), interaction:u32::try_from(header[5]).unwrap(),
        kind:u32::try_from(header[6]).unwrap(), phase:u32::try_from(header[7]).unwrap(), value_offset:u32::try_from(header[8]).unwrap(), value_count:u32::try_from(header[9]).unwrap(),
    };
    value.truncate(usize::try_from(record.value_count).unwrap());
    (record,value)
}

pub fn location(raw:&[u8])->Option<String>{
    let mut words=vec![0;128];
    loop {
        let offset=crate::json_k::ai_location(&mut words,raw).unwrap();
        match offset {
            -1 => return None,
            0 => {
                let n=u32::try_from(words.len()).unwrap();
                if n==u32::MAX { return None }
                words.resize(usize::try_from(n.saturating_mul(2)).unwrap(),0);
            }
            _ => {
                let p=usize::try_from(offset).unwrap();
                let bytes=words[p+1..][..usize::try_from(words[p]).unwrap()].iter()
                    .map(|&b|u8::try_from(b).unwrap()).collect();
                return Some(String::from_utf8(bytes).unwrap())
            }
        }
    }
}

pub fn diagnostic(tag:u32,v:exact_engine_api::Verdict)->String {
    let mut dst=[0;128];
    let n=crate::k::ai_diagnostic(&mut dst,tag,v as u32).unwrap();
    String::from_utf8(dst[..usize::try_from(n).unwrap()].to_owned()).unwrap()
}
