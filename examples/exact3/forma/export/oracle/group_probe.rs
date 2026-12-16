pub(crate) fn sample_group(f:&Folding,src:&str,rows:&[(&str,&str,&str)])->Vec<u8>{
    let cs=rows.iter().map(|&(d,t,v)|Candidate{dial:d.into(),token:t.into(),value:v.into()}).collect();
    let result=dials(f,src,cs,&mut |_|Fallback::Literal(Err((String::new(),"end".into()))),&Vocab::default());
    let mut out=vec![];
    let (status,why)=if !result.ops.is_empty(){(1u32,"")}else if result.kept!=0{(2,"")}else{(3,result.refused[0].2.strip_suffix("; as a literal, end").unwrap())};
    out.extend(status.to_le_bytes());out.extend((rows.len() as u32).to_le_bytes());
    for i in 0..rows.len(){out.extend((i as u32).to_le_bytes())}
    out.extend(why.as_bytes());out
}
