pub fn source(bytes:&[u8],start:u32,count:u32)->Option<&str>{
    crate::k::ai_image(bytes,start,count).unwrap().then(||{
        let i=start as usize;
        std::str::from_utf8(&bytes[i..i+count as usize]).unwrap()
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
        session:header[0], revision:header[1], generation:header[2] as u32,
        node:header[3] as u32, node_generation:header[4] as u32, interaction:header[5] as u32,
        kind:header[6] as u32, phase:header[7] as u32, value_offset:header[8] as u32, value_count:header[9] as u32,
    };
    value.truncate(record.value_count as usize);
    (record,value)
}

pub fn location(raw:&[u8])->Option<String>{
    let mut words=vec![0;128];
    loop {
        let offset=crate::json_k::ai_location(&mut words,raw).unwrap();
        match offset {
            -1 => return None,
            0 => words.resize(words.len()*2,0),
            _ => {
                let p=usize::try_from(offset).unwrap();
                let bytes=words[p+1..][..words[p] as usize].iter()
                    .map(|&b|u8::try_from(b).unwrap()).collect();
                return Some(String::from_utf8(bytes).unwrap())
            }
        }
    }
}
