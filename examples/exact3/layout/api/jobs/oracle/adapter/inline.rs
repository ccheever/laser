fn inline_action(mode:u32,kind:&QuestionKind,before:u32,left:u32,
    result:&Option<Result<FrameAnswer,LayoutRefusal>>,allow:bool,opt:bool)->u32 {
    let (tag,answer)=match result {
        None=>(5,0),
        Some(Ok(FrameAnswer::Layout(_)))=>(3,1),
        Some(Ok(FrameAnswer::Intrinsic(_)))=>(3,2),
        Some(Err(_))=>(4,3),
    };
    let action=jobs_k::ffi::la_jobs_inline(mode,question_tag(kind),before,left,tag,answer,allow,opt).unwrap();
    assert_ne!(action,0,"invalid inline reply");
    action
}
