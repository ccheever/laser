def patch(text,start,end,body):
    i=text.index(start)
    return text[:i]+body+text[text.index(end,i):]

dest=work/'candidate'
dest.mkdir(exist_ok=True)
text=(reference/'src/lib.rs').read_text()
(dest/'lib.rs').write_text(patch(text,'    CStr::from_bytes_until_nul','\n}', '    crate::k::as_sdk(&value).unwrap()'))
text=(reference/'src/aaudio.rs').read_text()
text=text[:text.index('    let mut builder:')]+(oracle/'adapter/open.rs').read_text()
text=text.replace('    sample_rate_hz: u32,','    job:crate::k::AsStream,')
text=patch(text,'        if !self.stream.is_null()', '\n    }\n}', '''        loop {
            match crate::k::as_drive(&mut self.job,0,true).unwrap(){
                6=>unsafe { AAudioStream_close(self.stream); },
                7=>unsafe { drop(Arc::from_raw(self.raw_user_data)); },
                8=>break,
                _=>unreachable!()
            }
        }''')
text=text.replace('self.sample_rate_hz','self.job.rate')
text=text.replace('if rc == AAUDIO_OK','if crate::k::as_control(rc).unwrap()')
text=text.replace('if user_data.is_null() || audio_data.is_null() || num_frames <= 0 {','''let samples=crate::k::as_pull(!user_data.is_null(),!audio_data.is_null(),num_frames).unwrap_or(0) as usize;
    if samples==0 {''').replace('let samples = (num_frames as usize).saturating_mul(2);','')
text=text.replace('if mismatch != 0 &&','if crate::k::as_wake(true,false,mismatch!=0).unwrap_or(0)==1 &&')
text=text.replace('if user_data.is_null() {','if crate::k::as_wake(!user_data.is_null(),true,false).unwrap_or(0)!=2 {')
text=text.replace('&& !state.disconnected.swap(true, Ordering::AcqRel)', '&& crate::k::as_notify(1,state.disconnected.swap(true, Ordering::AcqRel)).unwrap_or(false)')
text=text.replace('state.disconnected.store(true, Ordering::Release);\n    (state.wake)();','state.disconnected.store(true, Ordering::Release);\n    if crate::k::as_notify(2,false).unwrap_or(false){(state.wake)();}')
for i,name in enumerate(('Start','Pause','Stop'),4):
    text=text.replace('Refusal(format!("AAudioStream_request'+name+' failed ({rc})"))',f'message({i},rc)')
text+="""
fn message(tag:u32,rc:i32)->Refusal{
    let mut dst=[0;80];
    let len=crate::k::as_error(tag,rc,&mut dst).unwrap();
    Refusal(String::from_utf8(dst[..len as usize].to_vec()).unwrap())
}
"""
(dest/'aaudio.rs').write_text(text)
