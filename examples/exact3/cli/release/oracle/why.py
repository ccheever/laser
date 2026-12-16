from pathlib import Path
import shutil

CRATES=('exact_toolchain','exact_session_host','exact_session_api','exact_static_web','exact_session')
def compare(run,oracle,w,capture=False):
    shutil.copy(oracle/'why_cases.rs',w)
    stock=(run.tree/'cli/src/build_why.rs').read_text()
    # The two probes receive identical OS and typed build completions.
    # Preserve the original selection condition and outcome assembly.
    head=stock[:stock.index('pub fn why(')]
    head=head.replace('revision()', 'select(root:Option<&[u8]>,source:Option<&str>,load:impl FnOnce()->std::io::Result<Vec<u8>>)')
    head=head.replace('std::env::var_os("EXACT_TOOLCHAIN_ROOT")','root.map(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes)')
    head=head.replace('option_env!("EXACT_SOURCE_REVISION")','source')
    head=head[:head.index('    let path = std::env::')]+'''    let bytes=load().map_err(error)?;
    Ok(exact_toolchain::digest(&bytes))
}
pub fn route(subject:&str,host:bool,property:bool)->Option<(String,String)>{
'''
    route=stock[stock.index('    let path = Path::new(subject)'):stock.index('        #[cfg(unix)]')]
    route=route.replace('request.host.is_some()','host').replace('request.string("property").is_some()','property')
    source=head+route+'''return None;}
    Some((subject.to_string(),"app.contract".to_owned()))
}
pub fn emit(subject:&str,value:Result<exact_session_host::BuildRecord,String>)->Outcome{
    match value {
'''+stock[stock.index('        Ok(build) =>'):]
    adapter=(oracle/'adapter/why.rs').read_text().split('pub fn why(')[0]
    adapter=adapter.replace('fn select(', 'pub fn select(').replace('fn route(', 'pub fn route(')
    adapter+='''
pub fn emit(subject:&str,value:Result<exact_session_host::BuildRecord,String>)->Outcome{
    receipt(subject,true,Ok("pin".into()),|_,_|value.map(exact_session_api::Why::Build))
}
'''
    (w/'stock.rs').write_text(source)
    for typed,body in [(False,source),(True,adapter)]:
        (w/'why.rs').write_text(body)
        name='kwhy' if typed else 'stockwhy'
        flags=['--cfg','typed','-L','.','-lstatic=manual'] if typed else []
        run.link(w/'why_cases.rs',name,*flags,crates=CRATES)
        result=run.run(w/name)
        print(name,len(result.splitlines()),flush=True)
        if not typed:
            ref=result
            if capture:(oracle/'why.jsonl').write_text(ref)
            assert (oracle/'why.jsonl').read_bytes()==ref.encode()
        if result!=ref:
            for i,(x,y) in enumerate(zip(ref.splitlines(),result.splitlines())):
                if x!=y:raise AssertionError((i,x,y))
            raise AssertionError('length')
    run.report['why_cases']=len(result.splitlines())

def generated(run,oracle,w):
    shutil.copy(oracle/'generated_why.rs',w)
    shutil.copy(oracle/'adapter/why.rs',w/'linked.rs')
    run.link(w/'generated_why.rs','generated_why','-L','.','-lstatic=manual',crates=CRATES)
    count,roots,requests,real=map(int,run.run(w/'generated_why').split())
    assert count==1000000 and real==12 and 0<roots<count and 0<requests<count
    run.report['generated_why']=dict(paths=count,pins=roots,requests=requests,original=real)
    print(run.report['generated_why'],flush=True)
