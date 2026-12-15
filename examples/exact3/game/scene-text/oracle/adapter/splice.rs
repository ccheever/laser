    let trim=st_k::st_trim(value.as_bytes()).unwrap();
    let new=&value[trim as u32 as usize..(trim>>32) as usize];
    if !alone(new) {return Err(refusal(path,Unwritable::Value))}
    let (file,(span,insert))=find(files,path,seeds).map_err(|w|refusal(path,w))?;
    let old=&files[file].1;
    let mut buf=vec![0;old.len()+path.len()+new.len()+4];
    let place=[span.0 as u32,span.1 as u32,match insert{None=>0,Some("")=>1,_=>2}];
    let n=st_k::st_splice(old.as_bytes(),path.as_bytes(),new.as_bytes(),&place,&mut buf).unwrap();
    buf.truncate(usize::try_from(n).unwrap());
    Ok(Rewritten{file,text:String::from_utf8(buf).unwrap(),span,was:insert.is_none().then(||old[span.0..span.1].into())})
}
