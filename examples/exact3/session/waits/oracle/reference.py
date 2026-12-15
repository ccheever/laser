import os,re,json,subprocess
from pathlib import Path
from check import d,env,laser,run,commands

def rustc(rust,log,source,name):
    args=['rustc','--edition=2021','-Awarnings',str(source)]
    dirs=set()
    used={'exact_session','contract','contract_syntax','exact_plan','exact_core_route','exact_core_eval','exact_plan_observe','serde_json','exact_session_host'}
    for l in log.splitlines():
        if not l.startswith('{'):continue
        row=json.loads(l)
        for f in row.get('filenames',[]):
            dirs.add(str(Path(f).parent))
            lib=row['target']['name']
            if f.endswith('.rlib') and lib in used:
                args+=['--extern',lib+'='+f]
                used.remove(lib)
    assert not used,used
    args+=['-Ldependency='+p for p in sorted(dirs)]
    args+=['-Lnative='+str(d),'-o',str(d/name)]
    flags=d/(name+'.flags')
    flags.write_text('\n'.join(args[1:])+'\n')
    run('rustc','@'+str(flags),cwd=rust)

def harvest(rust,adapted=False):
    a='adapter' if adapted else 'original'
    env['CARGO_MANIFEST_DIR']=str(rust/'session')
    tests=(rust/'session/src/observed_tests.rs').read_text()
    for i,contract in enumerate(re.findall('contract::compile\\(\\s*r#"(.*?)"#,\n    \\)',tests,re.S)):
        (d/f'fixture{i}').write_text(contract)
    parts=['pub use exact_session::api;']
    for module in (['wait_wire','wait_eval'] if adapted else [])+['condition','observed']:
        src=(rust/'session/src'/(module+'.rs')).read_text().replace('//!','//')
        if module=='condition':
            src+='\npub fn checked(app:&Path,x:&str,b:bool)->Result<Until,String>{compile_checked(app,x,b)}\n'
        parts.append('mod '+module+' {\n'+src+'\n}')
    parts.append(Path('oracle/cases.rs').read_text())
    source=d/(a+'.rs')
    source.write_text('\n'.join(parts))
    log=run('cargo','build','--offline','--locked','-p','exact-session','--message-format=json',cwd=rust)
    rustc(rust,log,source,a)
    data=run(d/a,cwd=rust)
    (d/(a+'.jsonl')).write_text(data)
    return data

if __name__=='__main__':
    rust=Path(env['RUST_TREE'])
    print(len(harvest(rust)))

def generated(rust):
    text=(rust/'session/src/condition.rs').read_text()
    (d/'operands.rs').write_text(text[text.index('fn operands('):text.index('/// Whether')])
    fields=(d/'original.flags').read_text().splitlines()
    args=[s for s in fields if s.startswith('-Ldependency=')]
    args+=['--extern',next(s for s in fields if s.startswith('contract_syntax='))]
    args+=['-O','--edition=2021','-Lnative='+str(d),'-lstatic=waits',str(Path('oracle/generated.rs').resolve()),'-o',str(d/'generated')]
    flags=d/'generated.flags'
    flags.write_text('\n'.join(args)+'\n')
    run('rustc','@'+str(flags))
    n=int(run(d/'generated'))
    assert n==1000000
    return n
