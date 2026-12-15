use exact_sdui_wire::WireError;
pub fn extent(offset:usize, extra:usize)->Result<(),WireError> {
    let wide=|n|u64::try_from(n).map_err(|_|WireError::BudgetExceeded);
    error(crate::k::sh_extent(wide(offset)?,wide(extra)?).unwrap())
}
pub fn count(n:usize)->Result<u32,WireError> {
    extent(0,n)?;
    u32::try_from(n).map_err(|_|WireError::BudgetExceeded)
}
pub fn try_put(data:&mut Vec<u8>,s:&[u8])->Result<u64,WireError> {
    extent(data.len(),s.len())?;
    let p=u64::try_from(data.len()).unwrap();
    let n=u64::try_from(s.len()).unwrap();
    data.extend_from_slice(s);
    Ok(p | n<<32)
}
// Infallible Rust entry points have no error channel for oversized slices.
pub fn put(data:&mut Vec<u8>,s:&[u8])->u64 {
    try_put(data,s).expect("host span exceeds the K slice range")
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
