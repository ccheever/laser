"""Observe real calls in the mixed binaries, independently of the probes."""
import os
import re
from pathlib import Path

def install(work):
    src = (work/'port.rs').read_text()
    def mark(m):
        name = m[1]
        if 'fn r#' in m[0]:
            name=('index_' if name in {'slot','ordered'} else 'history_')+name
        body = m[0]
        guard = '''
    if std::env::var("APPLE_OMIT").as_deref()==Ok("NAME") {
        eprintln!("omitted NAME");
        return Ok(Default::default());
    }'''.replace('NAME',name)
        trace = '''
    if let Some(folder)=std::env::var_os("APPLE_TRACE") {
        static ONCE: std::sync::Once=std::sync::Once::new();
        ONCE.call_once(||std::fs::write(std::path::PathBuf::from(folder).join("NAME"),b"ok").unwrap());
    }'''.replace('NAME',name)
        assert 'LaserError::from_status(st)?;' in body or 'status(' in body, name
        return body.replace('{','{'+guard,1)+trace
    src,n=re.subn(r'pub fn ((?:ad_|at_|dev_|del_prior)\w*)\([^\n]*?\{.*?LaserError::from_status\(st\)\?;',mark,src,flags=re.S)
    assert n>0
    src,n=re.subn(r'pub fn r#(\w+)\([^\n]*?\{.*?status\([^\n]*?\)\?;',mark,src,flags=re.S)
    assert n>0
    path=work/'observed.rs'
    path.write_text(src)
    os.environ['BINDINGS']=str(path)
    os.environ.pop('APPLE_OMIT',None)

def observe(work,report,label,required,execute):
    folder=work/('seen-'+label)
    folder.mkdir(exist_ok=True)
    for item in folder.iterdir():
        if item.is_file(): item.unlink()
    os.environ['APPLE_TRACE']=str(folder)
    try:
        result=execute()
    finally:
        del os.environ['APPLE_TRACE']
    reached=sorted(p.name for p in folder.iterdir() if p.read_bytes()==b'ok')
    assert set(required.split())<=set(reached), (label,required,reached)
    report.setdefault('integration_entries',{})[label]=reached
    return result

def omit(report,run,entry,*cmd,reference=None):
    os.environ['APPLE_OMIT']=entry
    try:
        out=run(*cmd,reject=reference is None)
    finally:
        del os.environ['APPLE_OMIT']
    marker='omitted '+entry
    assert marker in out,(entry,out[-400:])
    if reference is None:
        assert 'panicked' in out, out[-400:]
    else:
        assert out.replace(marker+'\n','')!=reference
    report['commands'][-1]['command']='APPLE_OMIT='+entry+' '+report['commands'][-1]['command']
    report.setdefault('overlay_omissions_refused',[]).append(entry)
