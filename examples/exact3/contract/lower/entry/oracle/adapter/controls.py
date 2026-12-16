"""Reject skips, corrupted replies and equivalent scalar substitutions."""
import os,re,json,subprocess
from pathlib import Path

def instrument(code,keys):
    for key in keys:
        start=code.index('pub fn '+key+'(')
        end=code.index('    Ok(out_ret)',start)
        body=code[start:end]
        ty=re.search(r'-> Result<(u32|u64|bool),',body)[1]
        call='    let st = unsafe { laser_'+key+'('
        if call not in body: call='    let out_ret = session.'
        assert body.count(call)==1,key
        start+=body.index(call)
        bad='1'
        if key in ['cl_styles_fold_next','cl_component_tier_compiles_frames','cl_component_tier_compiles_defs','cl_styles_fold_grow','cl_cx_stops','cl_styles_class_find','cl_package_line']:
            bad='Default::default()'
        if key in ['cl_entry_child','cl_entry_prepare','cl_entry_revisit','cl_entry_memo','cl_entry_capture']: bad='u32::MAX'
        if key in ['cl_entry_batches','cl_finish_lower_result']: bad='4294967296'
        def change(kind):
            return f'''    if std::env::var("ENTRY_FAULT").as_deref()==Ok("{kind}_{key}") {{
        eprintln!("fault {kind}_{key}");
        return Ok({bad});
    }}
'''
        # Keep the mutable outputs and state transitions. Replay the exact
        # successful scalar instead of using the return from this invocation.
        use=f'''    if let Some(value) = crate::substitute("{key}",out_ret as u64) {{
        return Ok({("value!=0" if ty=="bool" else "value as "+ty)});
    }}
    crate::trace("{key}");
'''
        code=code[:start]+change('skip')+code[start:end]+change('replace')+use+code[end:]
    return code+'''
fn substitute(key: &str, value: u64) -> Option<u64> {
    use std::io::Write;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static OFFSET: AtomicUsize = AtomicUsize::new(0);
    let path=std::path::PathBuf::from(std::env::var_os("ENTRY_TAPE")?).join(key);
    if let Ok(target)=std::env::var("ENTRY_REPLAY") {
        if key!=target {return None;}
        let i=OFFSET.fetch_add(1,Ordering::Relaxed);
        return Some(std::fs::read_to_string(path).unwrap().lines().nth(i).unwrap().parse().unwrap());
    }
    writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),"{value}").unwrap();
    None
}
'''

def controls(root,keys,run,work):
    with (root/'lib.rs').open('a') as f:
        f.write((Path(__file__).parent/'probe.rs').read_text())
    text=run('cargo','test','--offline','--locked','-p','contract-lower','--lib',
             '--no-run','--message-format=json',cwd=root.parent)
    (exe,)=[json.loads(line)['executable'] for line in text.splitlines()
            if line.startswith('{') and json.loads(line).get('executable')]
    cmd=[exe,'--exact','entry_adapter_probes','--nocapture']
    def completed(folder):
        return sorted(x for p in folder.iterdir() for x in p.read_text().splitlines())
    trace=work/'real'
    tape=work/'answers'
    tape.mkdir()
    trace.mkdir()
    os.environ.update(ENTRY_TAPE=str(tape),ENTRY_TRACE=str(trace))
    assert '1 passed' in run(*cmd,cwd=root.parent)
    os.environ.pop('ENTRY_TRACE')
    os.environ.pop('ENTRY_TAPE')
    expected=completed(trace)
    assert set(expected)==set(keys)
    refused=[]
    for key in keys:
        for kind in ('skip','replace','replay'):
            name=kind+'_'+key
            path=work/name
            path.mkdir()
            env=dict(os.environ,ENTRY_TRACE=str(path))
            if kind=='replay': env.update(ENTRY_REPLAY=key,ENTRY_TAPE=str(tape))
            else: env.update(ENTRY_FAULT=name)
            p=subprocess.run(cmd,cwd=root.parent,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=30)
            (work/(name+'.log')).write_text(p.stdout)
            if kind=='replay':
                assert p.returncode==0 and '1 passed' in p.stdout,(name,p.stdout)
                assert completed(path)==[k for k in expected if k!=key] and completed(path)!=expected,name
            else:
                assert p.returncode and 'fault '+name in p.stdout and 'panicked at' in p.stdout,(name,p.stdout)
            refused.append(name)
    return refused
