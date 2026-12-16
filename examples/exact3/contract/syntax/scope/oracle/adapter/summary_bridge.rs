pub(super) fn collect<T:Wire>(value:&T,summary:bool,mut command:impl FnMut(&str))->[std::collections::HashSet<String>;5]{
    let mut d=Store::default();
    let root=value.pack(&mut d);
    let mut sets:[std::collections::HashSet<String>;5]=Default::default();
    let mut log=vec![0;64];
    loop{
        let n=if summary {
            scope_ffi::cs_summary(root,&d.rows,&d.cells,&d.ranges,&d.edges,&d.bytes,&mut log)
        }else{
            scope_ffi::cs_scope_collect(root,&d.rows,&d.cells,&d.ranges,&d.edges,&d.bytes,&mut log)
        }.unwrap();
        if n==NIL{log.resize(grow(log.len()),0);continue;}
        for row in log[..4*n as usize].chunks_exact(4){
            if row[0]==5 {command(d.text(row[1]));}
            else {assert!(sets[row[0] as usize].insert(d.string(row[1])));}
        }
        return sets;
    }
}
