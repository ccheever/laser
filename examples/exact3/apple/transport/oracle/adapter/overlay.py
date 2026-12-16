"""Replace the policy blocks and retain the original host ABI in scratch."""
from pathlib import Path
def install(folder,port):
    file=folder/'carrier.rs'
    s=file.read_text()
    def replace(old,new):
        nonlocal s
        assert s.count(old)==1,old
        s=s.replace(old,new)
    def section(start,end,new):
        a=s.index(start)
        replace(s[a:s.index(end,a)],new)
    replace('use exact_apple_session::BODY_CEILING;', '''use crate::ffi::*;
unsafe fn copy_text(ptr:*const c_char)->String {
    let data=CStr::from_ptr(ptr).to_bytes();
    let mut bytes=vec![0;data.len()];
    let n=at_lossy(data,&mut bytes).unwrap() as usize;
    if n>bytes.len(){
        bytes.resize(n,0);
        assert_eq!(at_lossy(data,&mut bytes).unwrap() as usize,n);
    }
    String::from_utf8(bytes).unwrap()
}''')
    replace('    BODY_CEILING','    at_ceiling().unwrap() as usize')
    section('    let s = &mut *raw.cast::<Session>();','\n}',(port/'oracle/adapter/poll.rs').read_text())
    replace('    Box::into_raw(Box::new(Reply::Response','    assert_eq!(at_reply(false,0).unwrap(),1);\n    Box::into_raw(Box::new(Reply::Response')
    for field in ['name','value','message']:
        replace('CStr::from_ptr('+field+').to_string_lossy().into_owned()','copy_text('+field+')')
    replace('    if let Reply::Response { headers','''    if !at_change(matches!(&*raw.cast::<Reply>(),Reply::Response{..}),true,0).unwrap(){return}
    if let Reply::Response { headers''')
    section('        if len > 0 {','\n    }', '''        if at_change(true,false,len as u64).unwrap() {
            let source=slice::from_raw_parts(bytes,len);
            let mut next=vec![0;len];
            let mut job=AtBody{size:len as u64,offset:0};
            loop {
                let n=at_window_body(job).unwrap() as usize;
                if n==0 {break}
                let start=job.offset as usize;
                if !at_write_body(&mut job,&source[start..start+n],&mut next[start..start+n]).unwrap(){return}
            }
            if job.offset==job.size {*body=next;}
        }''')
    section('    let kind = match kind {','        _ => panic!', '''    let kind = match at_reply(true,kind).unwrap() {
        2 => FailureKind::Network,
        3 => FailureKind::Refused,
        4 => FailureKind::Timeout,
''')
    a=s.index('    s.advance_live_clock();',s.index('fn exact_carrier_deliver('))
    replace(s[a:s.index('    let bytes = s.output(value);',a)],(port/'oracle/adapter/deliver.rs').read_text())
    replace('format!("unknown location {original}: {err:?}; open exact3:///")','''{
                let detail=format!("{err:?}");
                let fill=|dst:&mut [u8]|at_open_error(original.as_bytes(),detail.as_bytes(),dst).unwrap() as usize;
                let mut msg=vec![0;fill(&mut [])];
                assert_eq!(fill(&mut msg),msg.len());
                String::from_utf8(msg).unwrap()
            }''')
    replace('        settle(e);','        if at_transfer(2,0,true).unwrap()==9 { settle(e); }')
    section('    let Some(bytes) = s.engine()', '    let mut boxed =', '''    let op=at_transfer(1,0,true).unwrap();
    let image=match op{6=>s.engine().ok().and_then(|e|e.take_kept()),_=>unreachable!()};
    let bytes=match at_transfer(1,op,image.is_some()).unwrap(){
        7=>{*len=0;return ptr::null()},8=>image.unwrap(),_=>unreachable!()
    };
''')
    section('    let Ok(original) =','    let settle =', '''    let data=if url.is_null(){&[][..]}else{slice::from_raw_parts(url,url_len)};
    let mode=at_kept(data,!kept.is_null() && kept_len!=0).unwrap();
    let original=match mode&3{
        1=>"/", 2=>std::str::from_utf8(data).unwrap(), _=>return false
    };
    let kept_slice=if mode&4!=0{slice::from_raw_parts(kept,kept_len)}else{&[]};
''')
    replace('if !ptr.is_null() && len > 0 {','if at_free(!ptr.is_null(),len as u64).unwrap() {')
    section('    if plan.is_null()', '    let stripped =', '''    let data=if url.is_null(){&[][..]}else{slice::from_raw_parts(url,url_len)};
    if !at_location(!plan.is_null() && plan_len!=0,!url.is_null(),data).unwrap(){return}
    let bytes=slice::from_raw_parts(plan,plan_len);
    let location=std::str::from_utf8(data).unwrap();
''')
    replace('if req.method != "GET" && req.method != "POST"','if !at_launch(req.method.as_bytes()).unwrap()')
    section('            headers.extend_from_slice(name','        }\n        emit(','''            let off=headers.len();
            let n=at_pair(name.as_bytes(),value.as_bytes(),&mut []).unwrap() as usize;
            headers.resize(off+n,0);
            assert_eq!(at_pair(name.as_bytes(),value.as_bytes(),&mut headers[off..]).unwrap() as usize,n);
''')
    for i,expr in enumerate(['select_requests()','select_account_requests()','transport = true']):
        replace('(*raw.cast::<ArchiveRegistry>()).'+expr+';',f'select_link(&mut *raw.cast::<ArchiveRegistry>(),{i});')
    replace('    use crate::ArchiveRegistry;','''    use crate::ArchiveRegistry;
    fn select_link(reg:&mut ArchiveRegistry,i:u32) {
        match at_link(i).unwrap(){
            1=>reg.select_requests(),
            2=>reg.select_account_requests(),
            3=>reg.transport=true,
            _=>unreachable!()
        }
    }''')
    file.write_text(s)
    with (folder/'lib.rs').open('a') as f:
        print('\ninclude!(env!("BINDINGS"));',file=f)
    file=folder/'tests/bridge.rs'
    s=file.read_text()
    section('    let value=serde_json::json!', '    let bytes = value.into_bytes()', '''    use serde_json::json;
    let encoded=render(|dst|at_debug_body(body,dst).unwrap());
    let fields=[json!(capability.info()),json!(headers),json!(method),json!(target),json!(url)].map(|v|v.to_string());
    let [c,h,m,t,u]=fields.each_ref().map(|s|s.as_bytes());
    let value=render(|dst|at_debug(encoded.as_bytes(),c,h,m,t,u,*forced,dst).unwrap());
''')
    replace('    for id in ["list", "row-1", "row-2", "title", "save", "error"] {','''    for i in 0.. {
        let id=render(|dst|at_probe(i,dst).unwrap());
        if id.is_empty(){break}''')
    replace('let mut texts = BTreeMap::new();', 'let mut texts: [Vec<u8>;6]=Default::default();')
    replace('texts.insert(id, t);','texts[i as usize]=serde_json::to_vec(&t).unwrap();')
    section('    let value = serde_json::json!', '    let bytes = s.output(value);', '''    use serde_json::json;
    let [a,b,c,d,f,g]=texts.each_ref().map(Vec::as_slice);
    let encoded=render(|dst|at_texts(a,b,c,d,f,g,dst).unwrap());
    let fields=[json!(e.turns(0)),json!(e.url())].map(|v|v.to_string());
    let [r,u]=fields.each_ref().map(|s|s.as_bytes());
    let value=render(|dst|at_state(encoded.as_bytes(),r,u,dst).unwrap());
''')
    file.write_text(s+'''
fn render(fill:impl Fn(&mut [u8])->u64)->String{
    let mut result=vec![0;fill(&mut []) as usize];
    assert_eq!(fill(&mut result) as usize,result.len());
    String::from_utf8(result).unwrap()
}
''')
