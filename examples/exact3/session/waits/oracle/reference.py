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
    parts.append('mod columns {\n'+Path('vendor/observe/oracle/adapter/wire.rs').read_text()+'\n}')
    cases=Path('oracle/cases.rs').read_text()
    if adapted:
        parts.append(Path('oracle/damaged.rs').read_text())
        cases=cases.replace('fn main() {','fn main() {if std::env::var_os("WAIT_GENERATE").is_some(){damaged();return;}')
    parts.append(cases)
    source=d/(a+'.rs')
    source.write_text('\n'.join(parts))
    log=run('cargo','build','--offline','--locked','-p','exact-session','--message-format=json',cwd=rust)
    rustc(rust,log,source,a)
    images=d/(a+'.images')
    images.unlink(missing_ok=True)
    env['WAIT_IMAGES']=str(images)
    try: data=run(d/a,cwd=rust)
    finally: del env['WAIT_IMAGES']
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
    for lib in ['contract_syntax','exact_plan','contract','exact_plan_observe']:
        args+=['--extern',next(s for s in fields if s.startswith(lib+'='))]
    args+=['-O','--edition=2021','-Lnative='+str(d),'-lstatic=waits',str(Path('oracle/generated.rs').resolve()),'-o',str(d/'generated')]
    flags=d/'generated.flags'
    flags.write_text('\n'.join(args)+'\n')
    run('rustc','@'+str(flags))
    n=int(run(d/'generated'))
    assert n==1000000
    return n

def bypass():
    """Inject one early return per adapter entry, only in a scratch executable."""
    src=(d/'adapter.rs').read_text()
    names=['compile','compile_checked','values','observation','presented','evaluate','paths','observed']
    for name in names:
        pattern=r'((?:pub )?fn '+name+r'\([^{}]*?\) -> Result<[^{}]*?> \{)'
        seed='if std::env::var("SKIP_WAIT").as_deref()==Ok("'+name+'"){return Err("skipped K".into());}'
        src,n=re.subn(pattern,lambda m:m[1]+seed,src,count=1)
        assert n==1,name
    src=src.replace('let result = condition::checked(app, x, boolean);',
                    'let result = if boolean {condition::compile(app,x)} else {condition::checked(app,x,boolean)};')
    # Also exercise the actual scalar adapter for all revision vectors.
    revs=[]
    for line in Path('oracle/revisions.tsv').read_text().splitlines():
        a,b,c,w,h,tag,text=line.split('\t')
        revs.append(f'let r=condition::presented({a},{b},{c},{w},{h});println!("{{}}\\t{{}}",if r.is_ok(){{0}}else{{5}},r.unwrap_or_else(|s|s));')
    src=src.replace('fn main() {','fn main() {'+'\n'.join(revs),1)
    (d/'skipped.rs').write_text(src)
    args=(d/'adapter.flags').read_text().splitlines()
    args[2]=str(d/'skipped.rs')
    args[-1]=str(d/'skipped')
    (d/'skipped.flags').write_text('\n'.join(args)+'\n')
    env['CARGO_MANIFEST_DIR']=str(d/'workspace/session')
    run('rustc','@'+str(d/'skipped.flags'),cwd=d/'workspace')
    expected=''.join(line.split('\t',5)[5]+'\n' for line in Path('oracle/revisions.tsv').read_text().splitlines())
    expected+=Path('oracle/cases.jsonl').read_text()
    assert run(d/'skipped',cwd=d/'workspace')==expected
    for name in names:
        env['SKIP_WAIT']=name
        try:
            actual=run(d/'skipped',cwd=d/'workspace')
            assert actual!=expected and 'skipped K' in actual,name
        finally:
            del env['SKIP_WAIT']
    return names
