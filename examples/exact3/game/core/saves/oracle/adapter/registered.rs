// The registration supplies both the declared name and type id. Open
// codecs still own construction of their Rust object. No wire tag picks
// a game body, and a different declaration keeps its original codec.
fn resource_body(res:&crate::registry::ResourceEntry, shape:&Shape)->u32 {
    if crate::data::fnv1a(res.name.as_bytes())!=res.id {return 0}
    let Shape::Record(r)=shape else {return 0};
    if r.id!=res.id || r.fields.len()!=1 || r.fields[0].tag!=0 || r.name!=res.name {
        return 0
    }
    match (res.name,&r.fields[0].shape) {
        ("Table",Shape::Seq(item,_)) if matches!(**item,Shape::F32)=>1,
        ("content-lifecycle.Blob",Shape::Seq(item,_)) if matches!(**item,Shape::U8)=>2,
        ("Seen",Shape::U8)=>3,
        _=>0,
    }
}

fn save_resource_bytes(res:&crate::registry::ResourceEntry, shape:&Shape, raw:&[u8], w:&mut Writer)->bool {
    let body=resource_body(res,shape);
    if body==0 || raw.first()!=Some(&1) || raw.len()>u32::MAX as usize/2 {return false}
    let mut scratch=Scratch::<u8,64>::new(raw.len()-1);
    let mut dst=Scratch::<u8,64>::new(raw.len());
    let result=crate::ks::gc_saves_resource(res.id,body,true,raw,&mut scratch,&mut dst).unwrap();
    if result.code!=0 {return false}
    w.raw(&dst);
    true
}

fn read_resource_bytes<'a>(body:u32,id:u64,raw:&'a [u8],dst:&'a mut [u8])->Result<&'a [u8],LoadError> {
    let r=crate::ks::gc_saves_resource(id,body,false,raw,&mut [],dst).unwrap();
    let at=r.at as usize;
    match r.code {
        0=>Ok(&dst[..r.pos as usize]),
        1=>Err(DecodeError::End{at}.into()),
        2=>Err(DecodeError::Invalid{at,what:"a count within the bytes"}.into()),
        4=>Err(DecodeError::Invalid{at,what:"the end of the value"}.into()),
        _=>unreachable!("registered resource loan"),
    }
}

// The content owner checks the source budget and executes the game's
// resolver. Only lend the matching immutable bytes after it succeeds.
// A custom resolver may construct a different type, so retain its digest
// if it differs from the original source key.
fn resolved_digest(schema:&Schema,slot:usize,source:Option<&crate::Content>,saved:u64,current:u64)->u64 {
    let Some(source)=source else {return current};
    let res=schema.resources[slot];
    if saved!=current || res.name!="content-lifecycle.Blob" ||
        !schema.registration.initialisers.iter().any(|r|r.id==res.id && r.supplied) {
        return current
    }
    if resource_body(res,&(res.shape)())!=2 {return current}
    let mut result=current;
    source.each(|key,wire| {
        if key!=saved {return}
        let mut dst=Scratch::<u8,256>::new(wire.len());
        let root=crate::ks::gc_saves_root(res.id,save_count(slot),1,key,0,0,0,wire,&mut dst).unwrap();
        assert_eq!(root.code,0);
        result=root.digest;
    });
    result
}
