"""Trace successful calls in scratch bindings, then refuse one entry at a time."""
from pathlib import Path
import re,subprocess

def instrument(out):
    path=out/'abi/st.rs'
    def insert(m):
        return m[0].replace('    let st = unsafe','''
    static BLOCK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *BLOCK.get_or_init(|| std::env::var("ST_SKIP").as_deref()==Ok("NAME")) {
        eprintln!("blocked NAME");
        return Err(LaserError::OverflowTrap);
    }
    let st = unsafe'''.replace('NAME',m[1])).replace('    Ok(out_ret)', '''
    std::thread_local! { static LOGGED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if !LOGGED.with(|v|v.replace(true)) { crate::record_call("NAME"); }
    Ok(out_ret)'''.replace('NAME',m[1]))
    body=re.sub(r'(?ms)^pub fn ((?:st_|gc_)[a-z0-9_]+)\(.*?^\}',insert,path.read_text())
    path.write_text(body+r'''
fn record_call(name:&str) {
    use std::io::Write;
    let Some(log)=std::env::var_os("ST_TRACE") else{return};
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(log).unwrap();
    let cmd=std::env::current_exe().unwrap();
    let key=format!("{}\t{}\t{}\n",cmd.display(),std::thread::current().name().unwrap_or(""),name);
    f.write_all(key.as_bytes()).unwrap();
}
''')

def calls(trace):
    return [x.split('\t') for x in trace.read_text().splitlines()]

def bypass(trace,tree,out,env):
    candidates={}
    reached={}
    for exe,case,entry in calls(trace):
        suite=Path(exe).name.split('-')[0]
        reached.setdefault(suite,set()).add(case)
        if not case or case=='main' or 'seeded' in case: continue
        candidates.setdefault(entry,set()).add((exe,case))
    refused={}
    for entry,tests in sorted(candidates.items()):
        for exe,case in sorted(tests,key=lambda t:('work' in t[0] or 'linear' in t[0],len(t[1]),t[1])):
            result=subprocess.run([exe,'--exact',case],cwd=tree/'game/scene-text',
                env=dict(env,ST_SKIP=entry),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if result.returncode!=0 and 'blocked '+entry in result.stdout:
                (out/(entry+'.refused')).write_text(result.stdout)
                refused[entry]=[Path(exe).name.split('-')[0],case]
                break
        assert entry in refused,entry
    required=set(Path(__file__).with_name('required.txt').read_text().split())
    observed={entry for _,_,entry in calls(trace)}
    assert required <= observed, ('missing runtime calls',sorted(required-observed))
    assert observed == refused.keys(), ('entries without a failed bypass',sorted(observed-refused.keys()))
    return dict(reached={s:sorted(tests) for s,tests in sorted(reached.items())},bypass_refused=refused)

def isolate(trace,tree,out,run):
    """Attribute calls from anonymous workers and spawned CLI processes."""
    suites={'limits','linear','fuzz','publication','resident'}
    binaries={}
    named=set()
    for path,case,fn in calls(trace):
        suite=Path(path).name.split('-')[0]
        if suite in suites:
            binaries[suite]=path
            named.add((suite,case))
    isolated={}
    for suite,path in sorted(binaries.items()):
        names=run(path,'--list',cwd=tree/'game/scene-text')
        for line in names.splitlines():
            if not line.endswith(': test'): continue
            case=line.split(': test')[0]
            if (suite,case) in named or case=='resident_times': continue
            log=out/('worker-'+suite+'-'+case)
            result=run('env','ST_TRACE='+str(log),path,'--exact',case,cwd=tree/'game/scene-text')
            assert '1 passed' in result
            if log.is_file():
                isolated[suite+'/'+case]=sorted({r[2] for r in calls(log)})
    return isolated
