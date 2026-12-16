"""Enumerate generated calls and check both omission and answer substitution."""
from pathlib import Path
import re,subprocess,os,shutil

def log(name):
    return '''    if let Some(dir) = std::env::var("TRACE_WITNESS").ok().or_else(|| option_env!("TRACE_WITNESS").map(String::from)) {
        let path=std::path::Path::new(&dir).join("'''+name+'''");
        if !path.exists() { std::fs::write(path,b"return").unwrap(); }
    }
'''

def instrument(work,dest,challenge=None):
    src=(work/'abi/trace.rs').read_text()
    def traced(m):
        changed='    out_ret = !out_ret;\n' if challenge==m[1] else ''
        return m[0]+log(m[1])+changed
    src=re.sub(r'    let st = unsafe \{ laser_(lo_trace_\w+)\(.*\n    LaserError::from_status\(st\)\?;\n',traced,src)
    dest.write_text(src)
    entries=re.findall(r'^pub fn (lo_trace_\w+)\(',src,re.M)
    store=(work/'abi/trace_store.rs').read_text()
    def method(m):
        name='lo_store_'+m[1]
        entries.append(name)
        tail=m[2]
        if name==challenge:
            tail=tail.replace('Ok(true)','Ok(T)').replace('Ok(false)','Ok(true)').replace('Ok(T)','Ok(false)')
            tail=tail.replace('Ok(pair as u32)','Ok(!(pair as u32))').replace('Ok(value)','Ok(!value)')
        return m[0][:-len(m[2])]+log(name)+tail
    store=re.sub(r'    pub fn r#(\w+)\(.*?\n        status\([^\n]+\?;\n(.*?\n    \})',method,store,flags=re.S)
    dest.with_name('trace_store.rs').write_text(store)
    return sorted(entries)

def actual(work):
    src='\n'.join(p.read_text() for p in [*Path('oracle/adapter').glob('*.rs'),Path('oracle/fixture.rs')])
    used=set(re.findall(r'k::(lo_trace_\w+)\(',src))
    for name in re.findall(r'pub fn r#(\w+)\(',(work/'abi/trace_store.rs').read_text()):
        assert '.'+name+'(' in src
        used.add('lo_store_'+name)
    return used

def exercise(work):
    d=work/'controls'
    d.mkdir(exist_ok=True)
    dest=d/'trace_bindings.rs'
    entries=instrument(work,dest)
    src=Path('oracle/controls.rs').read_text()
    calls=d/'calls'
    env=dict(os.environ,TRACE_WITNESS=str(calls))
    direct=actual(work)
    assert set(entries)-direct=={'lo_trace_'+n for n in ('mac','frame','delta','events','outcome')}
    assert direct<=set(entries)
    patterns={n:('store.'+n[9:] if n.startswith('lo_store_') else 'k::'+n)+'(' for n in entries}
    assert all(src.count(call)==1 for call in patterns.values())
    def build(variant):
        (d/'control.rs').write_text(variant)
        subprocess.run(['rustc','--edition=2021','-Awarnings','control.rs','-L',str(work),'-lstatic=trace','-lstatic=store','-o','control'],cwd=d,check=True)
    def execute(mode):
        if calls.exists():shutil.rmtree(calls)
        calls.mkdir()
        r=subprocess.run([d/'control',mode],cwd=d,env=env,capture_output=True,text=True)
        if mode=='replace':
            assert r.returncode==42,(mode,r.returncode,r.stderr)
        else:
            assert r.returncode==0,(mode,r.stderr)
        return {p.name for p in calls.iterdir()}
    build(src)
    assert execute('original')==set(entries)
    rejected=[]
    for name,call in patterns.items():
        line=next(l for l in src.splitlines() if call in l)
        expr=line[line.index(call):line.index('.unwrap()')+9]
        answer='true' if 'assert!(' in line else line.split('unwrap(),')[-1].split(');')[0]
        # Complement the scalar at the successful native return. The adapter
        # must now forward the changed answer. Returning the original answer
        # even after a witnessed call is observable under this challenge.
        instrument(work,dest,name)
        seed=f'''    let mode=std::env::args().nth(1).unwrap();
    if mode=="skip" {{ return; }}
    let observed={expr};
    let original={answer};
    let returned=if mode=="replace" {{ original }} else {{ observed }};
    if !returned!=original {{std::process::exit(42);}}
    return;'''
        build(src.replace(line,seed))
        assert name in execute('challenge')
        assert name not in execute('skip')
        assert name in execute('replace')
        rejected.append(name)
    return dict(command="rustc --edition=2021 control.rs -L . -lstatic=trace -lstatic=store && ./control",entries=len(entries),direct=sorted(direct),skips_refused=len(rejected),replacements_refused=len(rejected),names=rejected)
