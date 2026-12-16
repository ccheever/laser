"""Track which unmodified tests actually call a generated K binding."""
import re

def traced(s):
    src=(s/'abi/sc.rs').read_text()
    out=s/'observed.rs'
    code='''#[path="abi/sc.rs"] mod k;
pub use k::{ScAuthored,ScStored,ScSource,ScDriveItem,ScPinFacts,ScAnchor,ScScreen,ScTickSample,ScVerdict};
use k::LaserError;
thread_local! {
    static ENTERED: std::cell::RefCell<std::collections::BTreeSet<&'static str>> = Default::default();
}
fn skipped(name:&str)->bool{
    static SKIP:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    let selected=SKIP.get_or_init(||std::env::var("SC_SKIP_K").ok()).as_deref()==Some(name);
    if selected {eprintln!("SC_BYPASS {name}");}
    selected
}
fn observe(name:&'static str){
    if std::thread::current().name()==Some("main"){
        if let Some(path)=std::env::var_os("SC_CLI_TRACE"){
            use std::io::Write;
            let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(file,"{name}").unwrap();
        }
        return;
    }
    ENTERED.with(|seen|{
        let mut seen=seen.borrow_mut();
        if seen.is_empty(){eprintln!("SC_RETURN {name}");}
        if seen.insert(name){eprintln!("SC_CALL {name}");}
    });
}
'''
    from pathlib import Path
    code+=Path('oracle/adapter/returns.rs').read_text()
    for head,name,params in re.findall(r'^(pub fn (sc_\w+)\((.*?)\) -> Result<.*?>) \{',src,re.M):
        args=','.join(p.split(':')[0].strip() for p in params.split(','))
        code+=head+' {\n    if skipped("'+name+'"){return Err(LaserError::Fail(9709));}\n    let result=k::'+name+'('+args+');\n'
        code+='    finish("'+name+'",result)\n}\n'
    out.write_text(code)
    return out

def tally(log):
    hits={}
    for chunk in re.split(r' +Running ',log)[1:]:
        which=chunk.split(' (')[0]
        names=re.findall(r'^test (\S+) \.\.\. ok$',chunk,re.M)
        if not names: continue
        seen=dict(re.findall(r'^---- (\S+) stdout ----\n(?:(?!^---- ).)*?SC_RETURN (sc_\w+)',chunk,re.M|re.S))
        hits[which]={n:seen.get(n) for n in sorted(names)}
    return hits
