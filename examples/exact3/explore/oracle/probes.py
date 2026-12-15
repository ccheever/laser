"""Compile the installed adapters against stock Rust with switchable ABI bypasses."""
from pathlib import Path
import hashlib, json, os, re, shutil, subprocess as sp, sys

def probe(root,rust,work,name,run,rustc):
    actor=name=='actor'
    path='data/actor-api' if actor else 'explore'
    src='lib.rs' if actor else 'search.rs'
    sandbox=work/'probe'
    dst=sandbox/path/'src'
    dst.mkdir(exist_ok=True,parents=True)
    for file in {src,'lib.rs'}:
        shutil.copyfile(rust/path/'src'/file,dst/file)
    run(sys.executable,root/'oracle/adapter/install.py',cwd=sandbox)
    bindings=(work/(name+'.rs')).read_text()
    pattern=r'^pub fn ('+name+r'_\w+)\([^\n]+ -> Result<u32, LaserError> \{'
    names=re.findall(pattern,bindings,re.M)
    expected=set(re.findall(r'^pub fn ('+name+r'_\w+)\(', (work/(name+'.lsrk')).read_text(),re.M))
    assert names and set(names)==expected,(names,expected)
    def inject(m):
        return m[0]+'\nif std::env::var("SKIP_ENTRY").as_deref()==Ok("'+m[1]+'"){return Ok(0);}'
    patched=sandbox/'bindings.rs'
    patched.write_text(re.sub(pattern,inject,bindings,flags=re.M))
    driver=sandbox/'compare.rs'
    source='#[path='+json.dumps(str(dst/src))+'] mod port;\n'
    if actor:
        with (dst/src).open('a') as f:
            f.write('\npub fn raw_budget(w:&mut [u64],raw:&[u8],n:u64)->u32{k::actor_budget_error(w,raw,n,!n).unwrap()}\n')
        source+='use port::raw_budget;\n'
    else:
        with (dst/src).open('a') as f:
            f.write('\npub use k::{explore_next,explore_detail};\n')
        # Extract just the stock parser blocks. Stop before model exploration,
        # and supply captured process bytes instead of spawning a million jobs.
        cli=(rust/'explore/src/main.rs').read_text()
        source+=cli[cli.index('fn quote('):cli.index('fn factory(')]
        source+=cli[cli.index('fn number<'):cli.index('fn model(')]
        source+='fn options(args:&[String])->Result<(usize,u64,usize),String>{\n'
        source+=cli[cli.index('    let (mut bound'):cli.index('    let (mut states')]
        source+='Ok((bound,seed,steps))}\nfn mutants(text:&str)->Result<(String,u8),String>{\n'
        source+=cli[cli.index('            let start = text'):cli.index('        _ => Err("Use model')]
    driver.write_text(source+(root/'oracle/probes.rs').read_text())
    exe=sandbox/'compare'
    original=os.environ.get('K_BINDINGS')
    os.environ['K_BINDINGS']=str(patched)
    try:
        rustc(driver,exe,True)
    finally:
        if original: os.environ['K_BINDINGS']=original
        else: os.environ.pop('K_BINDINGS',None)
    env=dict(os.environ)
    env.pop('SKIP_ENTRY',None)
    run(exe,'smoke',env=env)
    refused=[]
    for key in names:
        log=run(exe,'smoke',env=dict(env,SKIP_ENTRY=key),refuse=True)
        assert 'panicked at' in log,(key,log)
        refused.append(key)
    panics={}
    if not actor:
        for case in ('end','restore','request'):
            for side in ('stock','port'):
                log=run(exe,case,side,env=env,cwd=sandbox,refuse=True)
                reason='restored request' if case=='request' else 'no entry found for key'
                assert 'panicked at' in log and reason in log,(case,side,log)
            panics[case]=reason
    generated=json.loads(run(exe,'generate',env=env))
    assert generated and all(n>=1_000_000 for n in generated.values())
    print('generated',generated,'bypasses refused',refused,flush=True)
    return dict(panic_pairs=panics,seed=731,inputs=generated,bypasses_refused=refused,
                driver_sha256=hashlib.sha256(driver.read_text().replace(str(sandbox),"$PROBE").encode()).hexdigest())
