fn declaration_words(plan:&exact_plan::Plan)->Vec<u32>{
    plan.resources.iter().flat_map(|r|[r.name.0,r.initial.offset,r.initial.len,
        r.initial_args.offset,r.initial_args.len,r.reader as u32]).collect()
}

pub(crate) fn preserve_viewport_rows<T,E>(
    plan:&mut exact_plan::Plan,
    specialize:impl FnOnce(&mut exact_plan::Plan)->Result<T,E>
)->Result<T,E>{
    let saved={
        let columns=declaration_words(plan);
        let platform=plan.resources.iter().map(|r|platform(plan,r) as u8).collect::<Vec<_>>();
        let mut buf=vec![0;columns.len()];
        let count=k::web_viewport_snapshot(&platform,&columns,&mut buf).unwrap();
        buf.truncate(usize::try_from(count).unwrap());
        buf
    };
    let result=specialize(plan);
    let mut columns=declaration_words(plan);
    let restored=k::web_viewport_resume(result.is_ok(),&saved,&mut columns).unwrap();
    assert!(restored>=0);
    if restored>0 {
        for (r,c) in plan.resources.iter_mut().zip(columns.chunks_exact(6)) {
            (r.initial.offset,r.initial.len)=(c[1],c[2]);
            (r.initial_args.offset,r.initial_args.len)=(c[3],c[4]);
            r.reader=c[5]!=0;
        }
    }
    result
}
