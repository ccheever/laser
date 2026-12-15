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
    assert {'st_lex','st_parse','st_canonical_path','st_near_init','st_digits','st_cycles','st_structure','st_args','st_header','st_emitting'}<=refused.keys(),refused.keys()
    return dict(reached={s:sorted(tests) for s,tests in sorted(reached.items())},bypass_refused=refused)
