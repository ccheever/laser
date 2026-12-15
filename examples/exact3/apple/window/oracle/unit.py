import os, runpy
from pathlib import Path
controller=runpy.run_path(str(Path(__file__).with_name('controller.py')))
def supplement(work,src,mode):
    return controller['check'](work,src,mode)

paths=['src/window.rs','src/window/controller.rs','src/window/launch.rs','src/window/share.rs','src/viewport.rs']
base='base_scalar base_validate'
def segment(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
def original(tree):
    w,c,l,h,v=[(tree/p).read_text() for p in paths]
    assert 'let Some(&report) = sample.as_ref() else' in c and 'let (Some(mut handle), Ok(name))' in l
    return '''
use std::slice;
#[derive(Clone)]struct ShareRequest<Id>{origin:Option<u32>,title:String,text:String,url:Option<String>,pictures:Vec<Id>}
unsafe fn read<'a>(p:*const u8,n:usize)->Result<&'a str,()> {std::str::from_utf8(slice::from_raw_parts(p,n)).map_err(|_|())}
'''+h[h.index('pub(super) fn encode'):].replace('pub(super) fn','fn')+segment(w,'pub unsafe fn read_optional_utf8','#[doc(hidden)]\npub unsafe fn write_target')+'''
fn utf8(present:bool,opt:bool,s:&[u8])->bool{
    let p=if present{s.as_ptr()}else{std::ptr::null()};
    unsafe{if opt{read_optional_utf8(p,s.len()).is_some()}else{read_utf8_slice(p,s.len()).is_some()}}
}
fn stream(r:ShareRequest<u32>)->Vec<(u64,u64,u64)>{
    let mut parts=Vec::new();
    let start=encode(r,&mut parts);
    let mut cursor=0;
    let mut out=vec![];
    for (kind,value) in std::iter::once(start).chain(parts){
        let pos=if cursor>>32==kind as u64{cursor as u32}else{0};
        let successor=match kind {
            10|53=>11<<32,15=>0,14=>(14<<32)|(pos as u64+1),
            _=>((kind as u64)<<32)|(pos as u64+char::from_u32(value).unwrap().len_utf8() as u64)
        };
        out.push((cursor,((kind as u64)<<32)|value as u64,successor));
        cursor=successor;
    }
    out
}
#[derive(Clone,Copy,Debug)]enum Verdict{Refused,Accepted,Idle}
struct Session;
impl Session{
    fn record(&mut self,r:Result<(),String>){}
'''+segment(v,'    pub fn record_resize_with_insets','\n}')+'''
}
fn columns(present:bool,output:bool,cap:usize,n:usize)->usize{
    if !present|| !output||cap==0{return 0}
    '''+segment(v,'let n = rects.len().min(cap);','\n').replace('rects.len()','n')+'''
    n
}
'''
def oracle(tree):
    return original(tree)+r'''
fn main(){
    for origin in [None,Some(0),Some(u32::MAX)]{
        for (title,text,url,pictures) in [
            ("","X",None,vec![]),("","",None,vec![]),
            ("é🌱","A\0界",Some("é:x"),vec![0,u32::MAX,7]),("no","words",Some(""),vec![1])
        ]{
            let r=ShareRequest{origin,title:title.into(),text:text.into(),url:url.map(String::from),pictures:pictures.clone()};
            for (cursor,word,next) in stream(r){for (more,answer) in [(false,word),(true,next)]{
                case!(apple_window_share,answer,cursor,more,origin.is_some(),origin.unwrap_or(0),title.as_bytes(),text.as_bytes(),url.is_some(),url.unwrap_or("").as_bytes(),pictures);
            }}
        }
    }
    for p in [true,false]{for ok in [true,false]{
        for bytes in [b"".as_slice(),b"text",b"\xc0\x80",b"\0",b"\xed\xa0\x80","𐍈".as_bytes(),b"\xe2\x82"]{
            case!(apple_window_utf8,utf8(p,ok,bytes),p,ok,bytes);
        }
        for cap in [0,1,2,usize::MAX]{for n in [0,1,3,usize::MAX]{
            case!(apple_window_columns,columns(p,ok,cap,n),p,ok,cap,n);
        }}
        let sample=ok.then_some(());
        case!(apple_window_controller,if p {false}else{sample.is_some()},p,ok);
        case!(apple_window_launch,matches!((p.then_some(()),ok.then_some(())),(Some(_),Some(_))),p,ok);
    }}
    for v in [Verdict::Accepted,Verdict::Idle,Verdict::Refused]{case!(apple_window_resize,Session.record_resize_with_insets(Ok(v)),v as u32);}
}
'''
def generate(tree):
    return original(tree)+r'''
fn main(){
    let mut seed=9336459u64;
    let mut compared=0usize;
    for i in 0..1000000 {
        let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32)as u32};
        let bytes:Vec<u8>=(0..next()%40).map(|_|next() as u8).collect();
        let (p,o)=(i%5!=0,i%2==0);
        assert_eq!(utf8(p,o,&bytes),k::apple_window_utf8(p,o,&bytes).unwrap(),"{p} {o} {bytes:?}");
        let mut make=||->String{(0..next()%5).map(|_|char::from_u32(next()%0x110000).unwrap_or('\0')).collect()};
        let title=make();let text=make();let url=(i%3!=0).then(&mut make);
        let origin=(i%2!=0).then(&mut next);
        let pictures:Vec<u32>=(0..next()%4).map(|_|next()).collect();
        let r=ShareRequest{origin,title,text,url,pictures};
        for (cursor,word,next) in stream(r.clone()){
            for (more,answer) in [(false,word),(true,next)]{
                assert_eq!(answer,k::apple_window_share(cursor,more,origin.is_some(),origin.unwrap_or(0),r.title.as_bytes(),r.text.as_bytes(),r.url.is_some(),r.url.as_deref().unwrap_or("").as_bytes(),&r.pictures).unwrap(),"{origin:?} {:?} {:?} {:?} {:?} {cursor} {more}",r.title,r.text,r.url,r.pictures);
            }
        }
        compared+=1;
    }
    println!("{{\"share\":{compared},\"utf8\":{compared}}}");
}
'''
faults=[
    ('pack(kind: 15,payload: 0)','pack(kind: 15,payload: 1)','apple_window_share'),
    ('pack(kind: 53,payload: 0)','pack(kind: 53,payload: 1)','apple_window_share'),
    ('at+1)','at+2)','apple_window_share'),
    ('return not optional','return optional','apple_window_utf8'),
    ('cap<count','cap>count','apple_window_columns'),
    ('verdict==2','verdict==3','apple_window_resize'),
    ('not canvas and sample','not canvas or sample','apple_window_controller'),
    ('app and valid','app or valid','apple_window_launch')]

def install(tree):
    w,c,l,h,v=[tree/p for p in paths]
    s=w.read_text()
    s=s.replace(segment(s,'    if bytes.is_null() || len == 0 {','\n}'),'''    if bytes.is_null(){return None;}
    let data=slice::from_raw_parts(bytes,len);
    crate::k_window::apple_window_utf8(true,true,data).unwrap()
        .then(||core::str::from_utf8_unchecked(data).to_owned())''')
    s=s.replace('core::str::from_utf8(slice).ok()','''crate::k_window::apple_window_utf8(!bytes.is_null(),false,slice).unwrap()
        .then(||core::str::from_utf8_unchecked(slice))''')
    w.write_text(s)
    c.write_text(controller['install'](c.read_text()))
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'apple-unit-window/control'
    with (tree/'src/lib.rs').open('a') as f:
        f.write(f'\n#[allow(dead_code,unused_imports)] #[path="{work}/abi/entry.rs"] mod k_controller;\n')
        f.write('#[doc(hidden)] pub use k_controller::apple_control_update;\n')
        f.write('#[doc(hidden)] pub use k_window::{apple_window_controller,apple_window_columns};\n')
    build=tree/'build.rs'
    build.write_text(build.read_text().rsplit('}',1)[0]+
        f'    println!("cargo:rustc-link-search=native={work}");\n'
        '    println!("cargo:rustc-link-lib=static=apple_control");\n}\n')
    s=l.read_text()
    l.write_text(s.replace(segment(s,'    let (Some(mut handle), Ok(name))','    handle.window_name'),'''    let handle=retain_app(raw);
    let name=super::read(bytes,len);
    if !crate::k_window::apple_window_launch(handle.is_some(),name.is_ok()).unwrap(){
        return core::ptr::null_mut();
    }
    let mut handle=handle.unwrap();
    let name=name.unwrap();
'''))
    s=h.read_text()
    h.write_text(s[:s.index('    if request.url')]+'''    let get=|cursor,next|crate::k_window::apple_window_share(cursor,next,
        request.origin.is_some(),request.origin.unwrap_or_default(),request.title.as_bytes(),
        request.text.as_bytes(),request.url.is_some(),request.url.as_deref().unwrap_or("").as_bytes(),
        &request.pictures).unwrap();
    let word=|x:u64|((x>>32) as u32,x as u32);
    let start=word(get(0,false));
    let mut cursor=get(0,true);
    while cursor!=0 {
        parts.push(word(get(cursor,false)));
        cursor=get(cursor,true);
    }
    start
}
''')
    s=v.read_text()
    # The exported viewport macro expands in dependent crates. Resolve
    # its generated function at the definition site, like controller.
    local,macro=s.split('macro_rules! viewport_entries')
    old='let n = rects.len().min(cap);'
    assert local.count(old)==macro.count(old)==1
    call='apple_window_columns(true,true,cap as u64,rects.len() as u64).unwrap() as usize;'
    s=local.replace(old,'let n=crate::k_window::'+call)+'macro_rules! viewport_entries'+macro.replace(old,'let n=$crate::'+call)
    s=s.replace('''match result.and_then(|verdict| match verdict {
            Verdict::Accepted => Ok(1),
            Verdict::Idle => Ok(0),
            verdict => Err(format!(''','''match result.and_then(|verdict| match crate::k_window::apple_window_resize(match verdict {
            Verdict::Accepted=>1,Verdict::Idle=>2,_=>0
        }).unwrap() {
            x @ (0|1)=>Ok(x),
            _ => Err(format!(''')
    v.write_text(s)
