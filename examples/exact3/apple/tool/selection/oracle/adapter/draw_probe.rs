fn draw_answer(plan:&Plan,resident:bool,reply:std::result::Result<Vec<(&str,usize)>,&str>,
          asked:&mut bool,warnings:&mut Vec<(usize,String)>)->Result<CanvasSelection> {
    at_draw_run(plan,resident,||{
        assert!(!*asked);
        *asked=true;
        let list=reply.as_ref().map_err(|e|e.to_string())?;
        let mut names=Vec::new();
        let mut ends=Vec::new();
        let mut counts=Vec::new();
        for (name,n) in list {
            names.extend(name.as_bytes());
            ends.push(names.len() as u32);
            counts.push(*n as u64);
        }
        Ok((names,ends,counts))
    },|site,message|warnings.push((site,message)))
}

fn fetch_answer(host:impl FnMut(i64,&[u8])->(u32,Vec<u8>))->std::result::Result<Vec<(String,usize)>,String> {
    let (names,ends,arity)=at_draw_fetch(host)?;
    let mut at=0;
    Ok(ends.into_iter().zip(arity).map(|(end,count)|{
        let s=std::str::from_utf8(&names[at..end as usize]).unwrap().to_string();
        at=end as usize;
        (s,usize::try_from(count).unwrap())
    }).collect())
}
