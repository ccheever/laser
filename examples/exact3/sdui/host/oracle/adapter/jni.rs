// JNI converts local handles. K requests the copy and frames both results.
unsafe fn framed(raw:jlong, arena_id:jint, node_idx:Option<jint>)->Vec<u8>{
    let handle=handle_from_jlong(raw);
    let arena=jni_index(arena_id,false).ok();
    let node=node_idx.map(|v|jni_index(v,false).ok());
    let mut probe=true;
    let mut src=Vec::<u8>::new();
    let mut dst=vec![0;14];
    loop {
        let mut size=0;
        let mut digest=0;
        let ptr=if probe {ptr::null_mut()} else {src.as_mut_ptr()};
        let status=match (handle,arena,node) {
            (Some(h),Some(a),Some(Some(i)))=>unsafe{
                exact_sdui_remote_invoke_server_action(h,a,i,ptr,src.len(),&mut size,&mut digest)
            },
            (Some(h),Some(a),None)=>unsafe{exact_sdui_widget_take_event(h,a,ptr,src.len(),&mut size)},
            _=>SDUI_ERR_INVALID_ARG
        };
        let r=crate::k::sh_reply(node.is_some(),probe,status,size as u64,digest,&src,&mut dst).unwrap();
        if r!=0 {
            assert_eq!(r as u32,0);
            dst.truncate((r>>32) as usize);
            return dst
        }
        probe=false;
        src.resize(size,0);
        dst.resize(14+size,0);
    }
}
