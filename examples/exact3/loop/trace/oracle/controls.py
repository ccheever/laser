"""Detect even a scalar-perfect bypass of each ABI call."""
from pathlib import Path
import re,subprocess,os,shutil

def instrument(work,dest):
    src=(work/'abi/trace.rs').read_text()
    def log(m):
        return m[0]+'''    if let Some(dir) = std::env::var("TRACE_WITNESS").ok().or_else(|| option_env!("TRACE_WITNESS").map(String::from)) {
        let path=std::path::Path::new(&dir).join("'''+m[1]+'''");
        if !path.exists() { std::fs::write(path,b"return").unwrap(); }
    }
'''
    src=re.sub(r'    let st = unsafe \{ laser_(lo_trace_\w+)\(.*\n    LaserError::from_status\(st\)\?;\n',log,src)
    dest.write_text(src)
    return sorted(re.findall('^pub fn (lo_trace_\\w+)\\(',src,re.M))

def exercise(work):
    d=work/'controls'
    d.mkdir(exist_ok=True)
    entries=instrument(work,d/'trace_bindings.rs')
    src=Path('oracle/controls.rs').read_text()
    assert entries==sorted(re.findall(r'k::(lo_trace_\w+)\(',src))
    actual='\n'.join(Path('oracle/adapter',f+'.rs').read_text() for f in ['trace','host'])
    assert set(entries)==set(re.findall(r'k::(lo_trace_\w+)\(',actual))
    calls=d/'calls'
    env=dict(os.environ,TRACE_WITNESS=str(calls))
    rejected=[]
    for name in [None]+entries:
        if calls.exists():shutil.rmtree(calls)
        calls.mkdir()
        variant=src
        if name:
            # Substitute exactly the expected scalar from this control. No
            # later check reads the output of the skipped call, except parse
            # whose original projection is supplied explicitly.
            if name=='lo_trace_parse':
                variant=variant.replace('let source=', '''words[..13].copy_from_slice(&[10,11,u32::MAX as u64,9,0,12,u32::MAX as u64,u32::MAX as u64,13,0,1,(1<<32)+4,(13<<32)]);
    scratch[..5].copy_from_slice(b"atrue");
    let source=''')
            pattern=r'k::'+name+r'\(.*?\)\.unwrap\(\)'
            line=next(l for l in src.splitlines() if 'k::'+name+'(' in l)
            expected='true' if 'assert!(' in line else line.split('unwrap(),')[-1].split(');')[0]
            if name=='lo_trace_pretty':
                expected=str(len('  {\n    "id": "a",\n    "command": "true",\n    "writes": []\n  }'))+'u32'
            variant,n=re.subn(pattern,expected,variant)
            assert n==1
        (d/'control.rs').write_text(variant)
        subprocess.run(['rustc','--edition=2021','-Awarnings','control.rs','-L',str(work),'-lstatic=trace','-o','control'],cwd=d,check=True)
        subprocess.run([d/'control'],cwd=d,env=env,check=True)
        missing=set(entries)-set(p.name for p in calls.iterdir())
        if name:
            assert missing=={name},missing
            rejected.append(name)
        else:
            assert not missing,missing
    return dict(command="rustc --edition=2021 control.rs -L . -lstatic=trace && ./control",entries=len(entries),refused=len(rejected),names=rejected)
