use exact_sdui_wire::WireError;
pub fn put(data:&mut Vec<u8>,s:&[u8])->u64 {
    let p=data.len() as u64;
    data.extend_from_slice(s);
    p | (s.len() as u64)<<32
}
pub fn span(data:&[u8],s:u64)->&[u8] {
    &data[s as u32 as usize..][..(s>>32) as usize]
}
pub fn error(n:u32)->Result<(),WireError> {
    use WireError::*;
    if n==0 {return Ok(())}
    Err([ProfileMismatch,BadVersion,Truncated,InvalidTag,BudgetExceeded,CyclicParent,DepthExceeded,
         CyclicFormula,DuplicateAssignTarget,NonTextStringSink,NestedTableScan,OpLimitExceeded,
         InvalidUtf8,TrailingBytes,InvalidStyleIr,UnsupportedNodeKind][n as usize-1].clone())
}
pub fn finish(mut bytes:Vec<u8>,status:u64)->Result<Vec<u8>,WireError> {
    error(status as u32)?;
    bytes.truncate((status>>32) as usize);
    Ok(bytes)
}
