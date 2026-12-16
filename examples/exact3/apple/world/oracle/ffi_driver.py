from pathlib import Path

def install(s,change,region):
    s=region(s,'impl WakeCallback {','enum HandleInner {',Path('oracle/adapter/wake.inc').read_text())
    s=region(s,'    #[cfg(target_vendor = "apple")]\n    if let Some(ref layer) = host_layer {',
             '\n}',Path('oracle/adapter/resize.inc').read_text().rstrip())
    s=change(s,'if !crate::k::aw_valid(bytes).unwrap()','if !aw_c_text(bytes)')
    s=change(s,'registry.iter().find(|row| crate::k::aw_mount_match(surface_name.as_bytes(),row.surface.as_bytes()).unwrap())','aw_find(registry,surface_name)')
    s=change(s,'crate::k::aw_prefix(why.0.as_bytes(),out_cap as u64).unwrap() as usize','aw_prefix_size(why.0.as_bytes(),out_cap)')
    s=change(s,'if out_buf.is_null() || out_cap < len || len == 0 {','if !crate::k::aw_snapshot(!out_buf.is_null(),out_cap as u64,len as u64).unwrap() {')
    for i,msg in enumerate(['world surface name is null or not valid UTF-8','world save directory is not valid UTF-8',
            'world surface name is missing',None,'invalid world drawable size or scale',
            'CAMetalLayer must be mounted on the main thread',None,'CAMetalLayer pointer is unsupported on non-Apple targets'],1):
        if msg:s=change(s,'"'+msg+'"',f'aw_message({i})')
    s=region(s,'    let name_owned = unsafe { with_utf8', '    // SAFETY: The caller',
             Path('oracle/adapter/mount_text.inc').read_text())
    s=change(s,r'format!("the world table names no surface \"{surface_name}\"")','crate::aw_message_with(&aw_message(4),surface_name,&aw_message(9))')
    s=change(s,'format!("Metal host layer setup failed: {why}")','crate::aw_message_with(&aw_message(7),&why,"")')
    s=region(s,'    if session.ended() {','    Box::into_raw(Box::new(ExactWorldAudioHandle',"""    if crate::k::aw_audio(0,session.ended()).unwrap()!=1 {return std::ptr::null_mut();}
    let audio=session.audio_output();
    if crate::k::aw_audio(1,audio.is_some()).unwrap()!=2 {return std::ptr::null_mut();}
    let audio=audio.unwrap();
""")
    s=change(s,'    match handle.inner {','''    let live=matches!(&handle.inner,HandleInner::Live{..});
    let op=crate::k::aw_close_request(0,live,false).unwrap();
    match (op,handle.inner) {''')
    s=change(s,'        HandleInner::Live {\n            session,\n            #[cfg(target_vendor = "apple")]\n            host_layer,\n            _wake,\n        } => {','''        (1,HandleInner::Live {
            session,
            #[cfg(target_vendor = "apple")]
            host_layer,
            _wake,
        }) => {''')
    s=change(s,'                drop(_wake);\n                #[cfg(target_vendor = "apple")]\n                if let Some(layer) = host_layer {','''                match crate::k::aw_close_request(1,true,false).unwrap() {
                    2=>drop(_wake),
                    _=>unreachable!(),
                }
                #[cfg(target_vendor = "apple")]
                if crate::k::aw_close_request(2,true,host_layer.is_some()).unwrap()==3 {
                    let layer=host_layer.unwrap();''')
    s=change(s,'        HandleInner::Ended { _wake, .. } => {\n            drop(_wake);\n        }','        (2,HandleInner::Ended { _wake, .. }) => drop(_wake),\n        _=>unreachable!(),')
    s=region(s,'        let window = crate::AppleWindow::Host(host.clone());','\n    }\n    #[cfg(not(target_vendor = "apple"))]',Path('oracle/adapter/mount.inc').read_text())
    s=change(s,'    match WorldSession::start_row(row, crate::AppleWindow::Headless, facts, wake_fn, store) {',"""    let request=crate::k::aw_mount_next(0,false,true).unwrap();
    let answer=match request {
        2=>WorldSession::start_row(row,crate::AppleWindow::Headless,facts,wake_fn,store),
        _=>unreachable!(),
    };
    let completion=crate::k::aw_mount_next(request,false,answer.is_ok()).unwrap();
    match (completion,answer) {""")
    s=change(s,'        Ok(session) => Box::into_raw(Box::new(ExactWorldHandle {','        (3,Ok(session)) => Box::into_raw(Box::new(ExactWorldHandle {')
    s=change(s,'        Err(why) => ExactWorldHandle::ended(why, wake),','        (5,Err(why)) => ExactWorldHandle::ended(why,wake),\n        _=>unreachable!(),')
    return change(s,'#[cfg(test)]\nmod tests {',Path('oracle/adapter/ffi.inc').read_text()+'\n#[cfg(test)]\nmod tests {')
