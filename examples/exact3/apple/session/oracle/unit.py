paths=['src/lib.rs','src/core_product.rs','src/drive.rs','src/native.rs','src/settings.rs','src/mac_markdown.rs']
providers=['location/store.lsrk','location/url.lsrk']
base='base_scalar base_validate'

def cut(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
def original(tree):
    import json
    lib,core,drive,native,settings,md=[(tree/p).read_text() for p in paths]
    url=(tree.parent/'location/src/url.rs').read_text()
    table=json.loads((tree.parent/'scene/tables/scene.json').read_text())
    events=[r[1] for r in table['native_events']+table['native_field_events']]
    assert 'NativeEvent::of(kind)' in native and 'if let Some(check) = key_bound' in native
    assert 'Verdict::Accepted | Verdict::Idle | Verdict::Dropped' in lib
    assert 'if const { LINKS.selection() & exact_core_plan::WINDOWS != 0 }' in core
    assert 'if crate::plan_has_list(plan)' in core
    assert 'step["inspect"] == true' in drive and 'step["site"].as_u64()' in drive
    assert '(start != u32::MAX).then_some(selection)' in md
    limit=next(x for x in (tree.parent/'plan/observe/src/lib.rs').read_text().splitlines() if 'const PERSIST_LIMIT:' in x)
    return '''use std::borrow::Cow;
use std::{slice,str};
mod exact_engine_api {
'''+cut(url,'pub fn canonical','/// A declared Web')+cut(url,'fn clean(input:','fn decode_bytes(')+'''}
'''+cut(lib,'pub fn strip_app_scheme','\n}')+'''
}
'''+cut(lib,"unsafe fn read<'a>",'\n}')+'''
}
fn read_code(present:bool,s:&[u8])->u32{
    let p=if present{s.as_ptr()}else{std::ptr::null()};
    match unsafe{read(p,s.len())}{Ok(_)=>1,Err(e) if e.starts_with("missing")=>2,Err(_)=>3}
}
''' +limit+'''
fn key(app:&str,bundle:&str,name:&str)->Option<String>{
'''+cut(settings,'        if app.is_empty()','\n    }').replace('&self.bundle','bundle').replace('Some(CFString::new(&if','Some(if').replace('}))','})')+'''
}
const EVENTS:&[u32]=&'''+str(events)+''';
'''
def allocator(tree):
    from pathlib import Path
    rt=(tree/'src/no_std_rt.rs').read_text()
    methods=cut(rt,'unsafe impl GlobalAlloc for System {','#[panic_handler]')
    impl=methods.replace('unsafe impl GlobalAlloc for System {','impl System {')
    return ("mod rt {\n"+Path(__file__).with_name('allocator.rs').read_text()
            +cut(rt,'const MIN_ALIGN:', 'extern "C"')+'struct System;\n'+impl+'}\n')

def oracle(tree):
    return original(tree)+allocator(tree)+r'''
fn main(){
    rt::replay();
    for s in ["","x","a/b:c","http:x","https://example.com","HTTPS:","HtTp:foo","httpSx:","http:","htTpS:","http/://x","exact3-tier2-text:///items/1","exact3:///","x:/a/../b?c=d#é","é:x",":","a:b:c","file://x/%2e/y"]{
        let answer=strip_app_scheme(s);
        case!(apple_session_strip,matches!(answer,Cow::Owned(_)),s.as_bytes());
        for i in 0..=answer.len(){
            case!(apple_session_byte,answer.as_bytes().get(i).map_or(257,|b|*b as u32+1),s.as_bytes(),i,2048);
        }
    }
    for cap in [0,31,32,33,2047,2049]{
        case!(apple_session_byte,0,b"exact3:///x".as_slice(),0,cap);
    }
    for p in [false,true]{for s in [b"".as_slice(),b"/",b"a\0b",b"\x80",b"\xf0\x90","🌱".as_bytes()]{
        case!(apple_session_read,read_code(p,s),p,s.len(),s);
    }}
    for op in 0..3{for v in 0..6{
        let ok=match op{1=>v==4,2=>matches!(v,1|2|3),_=>v==1};
        case!(apple_session_success,ok,op,v);
    }}
    for product in [true,false]{for n in [0,1,2,3,u32::MAX]{
        case!(apple_session_back,if product||n<=1{0}else{n},product,n);
    }}
    for i in 0..16{
        let (a,b,c,d)=(i&1!=0,i&2!=0,i&4!=0,i&8!=0);
        case!(apple_session_drive,if a{1}else if b{2}else{i&12},a,b,c,d);
        if !d{case!(apple_session_rows,if a{c}else{b},a,b,c);}
    }
    for (app,bundle,name) in [("","app","items"),("app.example","app.example","items"),("other","app.example","items"),("a🌱","a","ø"),("x","","")]{
        let value=key(app,bundle,name);
        let mode=match &value{None=>0,Some(x) if x.starts_with("exact.app.")=>2,_=>1};
        case!(apple_session_settings,mode,app.as_bytes(),bundle.as_bytes());
        let bytes=value.as_deref().unwrap_or("").as_bytes();
        for i in 0..=bytes.len(){
            case!(apple_session_key,bytes.get(i).map_or(0,|b|*b as u32+1),mode,app.as_bytes(),name.as_bytes(),i);
        }
    }
    for n in [0,PERSIST_LIMIT-1,PERSIST_LIMIT,PERSIST_LIMIT+1,2*PERSIST_LIMIT,usize::MAX]{
        case!(apple_session_persist,n<=PERSIST_LIMIT,n);
    }
    for kind in [0,1,7,39,40,41,u32::MAX]{for bound in [true,false]{for n in [0,1,usize::MAX]{
        let action=if !EVENTS.contains(&kind){0}else if !bound{1}else if n==0{2}else{3};
        case!(apple_session_native,action,kind,bound,n);
    }}}
    for valid in [true,false]{for n in [0,1,usize::MAX]{for start in [0,u32::MAX-1,u32::MAX]{
        let action=if !valid{0}else if n!=0{3}else if start==u32::MAX{1}else{2};
        case!(apple_session_markdown,action,valid,n,start);
    }}}
}
'''
def generate(tree):
    return original(tree)+r'''
fn main(){
    let mut seed=0x237fea5u64;
    let mut buffer=[0u32;8192];
    let skip=std::env::args().nth(1).is_some();
    let mut compared=0usize;
    for i in 0..1000000{
        let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32)as usize};
        let mut s=String::from(["x:","https:","exact3://","HTTP:","/",""," :","x:///"][next()%8]);
        for _ in 0..next()%48{
            s.push([' ','#','/','?','a','X','é','\0','\\','%',':','.','\t','🌱','&','+'][next()%16]);
        }
        let want=strip_app_scheme(&s);
        assert_eq!(matches!(want,Cow::Owned(_)),k::apple_session_strip(s.as_bytes()).unwrap(),"{s:?}");
        let offset=if skip{0}else{k::apple_session_location(&mut buffer,s.as_bytes()).unwrap() as usize};
        assert!(offset>0);
        let n=buffer[offset] as usize;
        assert_eq!(n,want.len(),"{s:?}");
        assert!(buffer[offset+1..offset+1+n].iter().copied().eq(want.bytes().map(u32::from)),"{s:?}");
        let bytes:Vec<_>=(0..next()%40).map(|_|next()as u8).collect();
        let p=i%7!=0;
        assert_eq!(read_code(p,&bytes),k::apple_session_read(p,bytes.len()as u64,&bytes).unwrap(),"{p} {bytes:?}");
        let app=if i%7==0{""}else{s.as_str()};
        let bundle=if i%3==0{app}else{"main"};
        let name=if i%2==0{"items"}else{"界"};
        let value=key(app,bundle,name);
        let mode=k::apple_session_settings(app.as_bytes(),bundle.as_bytes()).unwrap();
        assert_eq!(value.is_none(),mode==0,"{app:?} {bundle:?}");
        let mut actual=vec![];
        for j in 0..512{
            let b=k::apple_session_key(mode,app.as_bytes(),name.as_bytes(),j).unwrap();
            if b==0{break}actual.push((b-1)as u8);
        }
        assert_eq!(actual,value.unwrap_or_default().as_bytes(),"{app:?} {bundle:?} {name:?}");
        compared+=1;
    }
    println!("{{\"strip\":{compared},\"location\":{compared},\"read\":{compared},\"settings\":{compared},\"key\":{compared}}}");
}
'''
generated_bypass='apple_session_location'
faults=[
    ('if align<=16:', 'if align<16:', 'apple_session_allocator'),
    ('replacement>limit-align', 'replacement>=limit-align', 'apple_session_allocator'),
    ('if replacement<size:', 'if replacement>size:', 'apple_session_allocator'),
    ('i!=4 and i!=5','i!=4 or i!=5','apple_session_strip'),
    ('p=loc_location_of(edit a:,raw:)','p=raw','apple_session_byte'),
    ('not present: return 2','not present: return 3','apple_session_read'),
    ('verdict==4','verdict==3','apple_session_success'),
    ('count<=1','count<1','apple_session_back'),
    ('if inspect: return 1','if inspect: return 2','apple_session_drive'),
    ('app.len==bundle.len','app.len!=bundle.len','apple_session_settings'),
    ('b".state."','b".State."','apple_session_key'),
    ('size<=16384','size<16384','apple_session_persist'),
    ('kind>=40','kind>40','apple_session_native'),
    ('if dynamic: return lists','if dynamic: return windows','apple_session_rows'),
    ('start==4294967295','start==4294967294','apple_session_markdown')]

def install(tree):
    lib,core,drive,native,settings,md=[tree/p for p in paths]
    s=lib.read_text()
    def replace(a,b,body):
        nonlocal s
        s=s.replace(cut(s,a,b),body)
    replace("pub fn strip_app_scheme(", '\n}', '''pub fn strip_app_scheme(original:&str)->Cow<'_,str>{
    if !k_session::apple_session_strip(original.as_bytes()).unwrap(){return Cow::Borrowed(original);}
    let mut scratch=vec![0u32;128];
    loop {
        let p=k_session::apple_session_location(&mut scratch,original.as_bytes()).unwrap() as usize;
        if p!=0 {
            let bytes=scratch[p+1..p+1+scratch[p] as usize].iter().map(|x|*x as u8).collect();
            return Cow::Owned(String::from_utf8(bytes).unwrap());
        }
        let cap=scratch.len().checked_mul(2).filter(|n|*n<=u32::MAX as usize).expect("location scratch exceeds u32");
        scratch.resize(cap,0);
    }''')
    replace("unsafe fn read<'a>",'\n}', '''unsafe fn read<'a>(bytes:*const u8,len:usize)->Result<&'a str,String>{
    let data=if bytes.is_null()||len==0{&[][..]}else{slice::from_raw_parts(bytes,len)};
    match k_session::apple_session_read(!bytes.is_null(),len as u64,data).unwrap(){
        1=>Ok(core::str::from_utf8_unchecked(data)),
        2=>Err("missing UTF-8 bytes; supply a string".into()),
        _=>Err(core::str::from_utf8(data).unwrap_err().to_string())
    }''')
    s+='''
fn apple_result(op:u32,v:&Verdict)->bool {
    let tag=match v{Verdict::Accepted=>1,Verdict::Idle=>2,Verdict::Dropped=>3,Verdict::Queued=>4,_=>0};
    k_session::apple_session_success(op,tag).unwrap()
}
'''
    for old,new in [
        ('if v == Verdict::Accepted {','if apple_result(0,&v) {'),
        ('if v == Verdict::Queued {','if apple_result(1,&v) {'),
        ('Verdict::Accepted | Verdict::Idle | Verdict::Dropped => Ok(()),','v if apple_result(2,&v) => Ok(()),'),
        ('Verdict::Accepted => Ok(()),','v if apple_result(0,&v) => Ok(()),'),
        ('if count <= 1 {','let count=k_session::apple_session_back(false,count).unwrap();\n            if count==0 {')]:
        assert old in s,old
        s=s.replace(old,new,2 if old.startswith("Verdict::Accepted =>") else 1)
    lib.write_text(s)
    s=core.read_text().replace('if const { LINKS.selection() & exact_core_plan::WINDOWS != 0 } {','if crate::k_session::apple_session_rows(false,const { LINKS.selection() & exact_core_plan::WINDOWS != 0 },false).unwrap() {')
    core.write_text(s.replace('if crate::plan_has_list(plan) {','if crate::k_session::apple_session_rows(true,false,crate::plan_has_list(plan)).unwrap() {'))
    s=drive.read_text().replace('if step["inspect"] == true {','''let mode=crate::k_session::apple_session_drive(step["inspect"]==true,
            step["site"].as_u64().is_some(),step["open"].as_str().is_some(),step.get("reply").is_some()).unwrap();
        if mode==1 {''')
    s=s.replace('if let Some(node) = step["site"].as_u64() {','if mode==2 {let node=step["site"].as_u64().unwrap();')
    s=s.replace('if let Some(url) = step["open"].as_str() {','if mode&4!=0 {let url=step["open"].as_str().unwrap();')
    drive.write_text(s.replace('if let Some(reply) = step.get("reply") {','if mode&8!=0 {let reply=&step["reply"];'))
    s=native.read_text()
    native.write_text(s.replace(cut(s,'    let kind = NativeEvent::of(kind)','    Ok(Event::Native'),'''    let tag=kind;
    if crate::k_session::apple_session_native(tag,true,len as u64).unwrap()==0 {
        return Err("unknown native event; regenerate the scene table".into());
    }
    let kind=NativeEvent::of(tag).ok_or("unknown native event; regenerate the scene table")?;
    let check=key_bound.map_or(Ok(()),|f|f(kind,len));
    let value=match crate::k_session::apple_session_native(tag,check.is_ok(),len as u64).unwrap(){
        1=>return Err(check.unwrap_err().into()),
        2=>String::new(),
        _=>super::read(value,len)?.into()
    };
'''))
    s=settings.read_text()
    s=s.replace(cut(s,'        if app.is_empty()','\n    }'),'''        let mode=crate::k_session::apple_session_settings(app.as_bytes(),self.bundle.as_bytes()).unwrap();
        if mode==0{return None;}
        let mut data=Vec::new();
        loop {
            let word=crate::k_session::apple_session_key(mode,app.as_bytes(),name.as_bytes(),
                u32::try_from(data.len()).expect("key exceeds u32")).unwrap();
            if word==0{break;}
            data.push((word-1)as u8);
        }
        Some(CFString::new(std::str::from_utf8(&data).unwrap()))''')
    s=s.replace('string.char_len() as usize > PERSIST_LIMIT','!crate::k_session::apple_session_persist(string.char_len() as u64).unwrap()')
    settings.write_text(s.replace('text.len() > PERSIST_LIMIT','!crate::k_session::apple_session_persist(text.len() as u64).unwrap()'))
    s=md.read_text()
    md.write_text(s.replace(cut(s,'    let json = if command.is_empty()', '    CString::new(json)'),'''    let json=match crate::k_session::apple_session_markdown(true,command.len() as u64,start).unwrap(){
        1=>wire::style(source,None),2=>wire::style(source,Some(selection)),
        _=>wire::edit(source,selection,command,argument)
    };
'''))
