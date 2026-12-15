// Expose the private payload and viewport decisions for differential tests.
fn format_commit_payload(kind:&GestureCommitKind)->Option<String>{
    let s=kind.format_payload();
    apple_gesture_commit(kind.wire_id(),s.len() as u64).unwrap().then_some(s)
}
fn reorder_viewport(f:ExactReorderListQuery,ctx:*mut c_void,id:u32)->Option<ReorderViewport>{
    Loan(&mut [1,1,0,0,0,0]).port(f,ctx,id.into())
}
