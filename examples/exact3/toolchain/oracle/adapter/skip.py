"""Compile an early-success copy of each K binding and exercise the real call audit."""
import os,re,subprocess
from audit import audit

def probe(work,bindings,required,fingerprint):
    folder=work/'skip'
    folder.mkdir(exist_ok=True)
    source=bindings.read_text()
    (folder/'xtc.rs').write_text(source)
    calls=[]
    def early(match):
        name,params=match[2],match[3]
        if name not in required:return match[0]
        args=[]
        for arg in params.split(', '):
            kind=arg.split(': ')[1]
            if kind.startswith('&mut '):args.append('&mut []')
            elif kind.startswith('&'):args.append('&[]')
            elif kind=='bool':args.append('false')
            elif kind in ('u32','u64','i64','i32','u8'):args.append('0')
            else:raise ValueError(kind)
        invoke=name+'('+','.join(args)+').expect("'+name+'");'
        calls.append('if skip=="*" || skip=="'+name+'" { bypass::'+invoke+' } else { xtc::'+invoke+' }')
        return match[1]+'\n    return Ok(Default::default());'
    bypass=re.sub(r'(?m)^(pub fn (xtc_\w+)\(([^\n]*)\) -> Result<\w+, LaserError> \{)',early,source)
    assert len(calls)==len(required)
    (folder/'bypass.rs').write_text(bypass.replace('crate::xtc::xtc_call_log','crate::bypass::xtc_call_log'))
    (folder/'control.rs').write_text('''#![allow(unreachable_code,unused_variables,unused_imports,dead_code)]
mod xtc;
mod bypass;
fn main(){
    let skip=std::env::args().nth(1).unwrap();
'''+'\n'.join(calls)+'\n}\n')
    cmd=['rustc','--edition=2021','control.rs','-L','..','-l','static=xtc','-o','control']
    subprocess.run(cmd,cwd=folder,check=True)
    log=folder/'observed'
    env=dict(os.environ,XTC_SYMBOLS=str(log))
    for case in ['','*']+sorted(required):
        log.write_text('')
        subprocess.run(['./control',case],cwd=folder,env=env,check=True)
        result=audit(log,required,fingerprint)
        if case=='':
            try:audit(log,required,'different-artifact')
            except ValueError:pass
            else:raise AssertionError('stale graph accepted')
        expected=sorted(required) if case=='*' else ([case] if case else [])
        assert result['unreached']==expected,(case,result)
        assert all(n==1 for n in result['symbols'].values())
    return {'build':' '.join(cmd),'stale_artifacts':1,'positive':len(required),'single_omissions':len(required),'all_skipped':1}
