fn spans_for<'a>(text:&mut Vec<u8>,values:impl Iterator<Item=&'a str>)->Vec<u32>{
    let mut rows=Vec::new();
    for s in values {
        rows.extend([u32::try_from(text.len()).unwrap(),s.len().try_into().unwrap()]);
        text.extend_from_slice(s.as_bytes());
    }
    rows
}
fn review<'a>(artifact:&[u8],claimed:&str,recipe:&str,expected:&str,closed:bool,unknown:&[String],
    fields:impl Iterator<Item=&'a str>,text:&[u8],strings:&[u32],candidates:&[u32],derives:u32,slots:&[u8],routed:bool)->Result<(),String>{
    let mut previous=Vec::new();
    let unknown=spans_for(&mut previous,unknown.iter().map(String::as_str));
    let rows=spans_for(&mut previous,fields);
    let count=candidates.len()/5;
    let mut size=128usize;
    let mut index=vec![0;6+6*count];
    let mut scratch=vec![0;strings.len()/2+8*count];
    let mut kept=vec![0;slots.len()/2];
    loop{
        let mut dst=vec![0;size];
        let n=lower_abi::web_lower_review(artifact,claimed.as_bytes(),recipe.as_bytes(),expected.as_bytes(),
            &previous,&unknown,&rows,closed,text,strings,candidates,derives,slots,routed,
            &mut vec![0;(size*4).min(u32::MAX as usize)],&mut vec![0;size],&mut scratch,&mut vec![0;(text.len()+size).min(u32::MAX as usize)],
            &mut vec![0;(strings.len()+size).min(u32::MAX as usize)],&mut vec![0;(text.len()+size).min(u32::MAX as usize)],&mut vec![0;size],&mut kept,
            &mut vec![0;(previous.len()+size+count*64).min(u32::MAX as usize)],&mut index,&mut dst).unwrap();
        match n {
            0=>return Ok(()),
            -1=>size=crate::lowering::grow_slice(size),
            n=>{dst.truncate(usize::try_from(n).unwrap());return Err(String::from_utf8(dst).unwrap())}
        }
    }
}
