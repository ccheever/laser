"""Observe completed foreign calls. In a fresh process withhold one at a time."""
import os,re,subprocess
from pathlib import Path

def instrument(src):
    calls=[]
    def intercept(match):
        name=match[1]
        calls.append(name)
        return match[0]+f'''
    if crate::skip("{name}") {{
        eprintln!("withheld {name}");
        return Err(LaserError::UnknownStatus(u32::MAX));
    }}'''
    src=re.sub(r'^pub fn (ast_\w+)\(.*? -> Result<.*? \{',intercept,src,flags=re.M)
    def record(m):
        assert m[1] in calls
        return m[0]+f'\n    crate::observe("{m[1]}");'
    src,n=re.subn(r'    let st = unsafe \{ laser_(ast_\w+)\(.*?\};',record,src)
    assert n==len(calls)>0,(n,len(calls))
    return src+'''
fn skip(name:&str)->bool {
    static TARGET:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    TARGET.get_or_init(||std::env::var("AST_SKIP").ok()).as_deref()==Some(name)
}
fn observe(name:&'static str) {
    use std::{collections::HashSet,sync::{OnceLock,Mutex},io::Write};
    static LOG:OnceLock<Option<std::ffi::OsString>>=OnceLock::new();
    static SEEN:OnceLock<Mutex<HashSet<&str>>>=OnceLock::new();
    if let Some(path)=LOG.get_or_init(||std::env::var_os("AST_WATCH")) {
        if SEEN.get_or_init(Default::default).lock().unwrap().insert(name) {
            writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),"{} {}",name,std::env::var("AST_CASE").unwrap_or_default()).unwrap();
        }
    }
}
'''

def witnesses(watch):
    return dict(line.split(' ',1) for line in watch.read_text().splitlines())

def withhold(work,exe,observed):
    refused=[]
    for name in sorted(observed):
        path=work/'withheld.jsonl'
        path.unlink(missing_ok=True)
        proc=subprocess.run([exe],env=dict(os.environ,AST_SKIP=name,AST_FOCUS=observed[name],AST_TRACE=str(path)),
                            stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True)
        assert proc.returncode!=0 and f'withheld {name}\n' in proc.stderr,(name,proc.stderr[-800:])
        refused.append(name)
    return refused

def entries(folder):
    return set(re.findall(r'\bast::(ast_\w+)\s*\(', '\n'.join(p.read_text() for p in folder.glob('*.rs'))))
