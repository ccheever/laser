fn snapshot_formats(e:&Expr,out:&mut Vec<u8>){
    match e{
        Expr::Str(s,_)=>{
            out.push(1);
            out.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            out.extend(s.as_bytes());
        }
        Expr::Ternary(_,a,b,_)=>{
            out.push(2);
            snapshot_formats(a,out);
            snapshot_formats(b,out);
        }
        _=>out.push(0),
    }
}
fn snapshot_issue_rows(errors:&[CompileError])->(Vec<u32>,Vec<u8>){
    let (mut raw,mut ids)=(Vec::new(),Vec::new());
    for e in errors {
        ids.extend(e.id.as_bytes());
        let s=e.span;
        raw.extend([s.line,s.col,s.end_col,s.source_id,u32::try_from(ids.len()).unwrap()]);
    }
    (raw,ids)
}
