pub(crate) fn clocks(file:&mut File,names:Option<&HashMap<String,String>>)->Result<(),SyntaxError>{
    let mut extra=256;
    loop {
        let mut d=Store::default();
        let id=file.pack(&mut d);
        let mut table=vec![];
        for (k,v) in names.into_iter().flatten(){table.extend([6,d.word(k),d.word(v),0]);}
        let mut meta=d.reserve(0,extra);
        let mut log=[0;4];
        let status=scope_ffi::cs_resolve_clock_timelines(id,names.is_none(),&table,&mut d.rows,&mut d.cells,&mut d.ranges,&d.edges,&mut d.bytes,&mut meta,&mut log).unwrap();
        if status==NIL {extra=grow(extra);continue;}
        file.apply(&d,id);
        return if status==0 {Ok(())}else{Err(d.error(&log))};
    }
}
