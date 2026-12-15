import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path
from prepare import tree, work, original, overlay

laser = os.environ['LASER']
report = dict(host=platform.platform(), rust_pin=os.environ['EXACT3_PIN'],
              compiler_pin=os.environ['K_PIN'], rung1={}, rung2={}, rung3={})
commands = report['rung1']['commands'] = []
src = work/'aa.lsrk'
archive = work/'libaa.a'
binding = work/'abi/aa.rs'
cargo = ['--locked','--offline','-p','exact-apple-auth']
parts = Path('sources').read_text().splitlines()

def run(*args, cwd=None, negative=False):
    cmd = shlex.join(map(str,args))
    if cwd: cmd = f'(cd {cwd} && {cmd})'
    for key,value in [('LASER',laser),('WORK',work),('CARGO_TARGET_DIR',work.parent),('RUST_TREE',tree),('CRATE',Path.cwd())]:
        cmd = cmd.replace(str(value),'$'+key)
    commands.append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if bool(p.returncode) != negative:
        raise RuntimeError(cmd+'\n'+p.stdout[-6000:])
    return p.stdout

def source():
    return '\n'.join(Path(p+'.lsrk').read_text() for p in parts)

def build():
    report['rustc']=run('rustc','--version').strip()
    src.write_text(source())
    report['rung1']['sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    proof=json.loads(run(laser,'verify',src,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    approved=proof['lean_approved_sites']
    report['rung1'].update(approved=approved,residual=proof['lean_total_sites']-approved)
    run(laser,'build',src,'--lean','--release','--emit-abi',binding.parent,'--static-lib',archive)
    os.environ['AA_BINDING']=str(binding)
    os.environ['AA_LIB']=str(work)

def replay():
    global commands
    info=report['rung2']
    commands=info['commands']=[]
    cwd=original()
    run('cargo','build',*cargo,'--release','--example','vectors',cwd=cwd)
    vectors=run(work.parent/'release/examples/vectors')
    saved=Path('oracle/vectors.lsrk')
    (work/'vectors.lsrk').write_text(vectors)
    assert saved.read_text()==vectors, 'different Rust answers in $WORK/vectors.lsrk'
    tests=work/'replay.lsrk'
    tests.write_text(source()+'\n'+vectors)
    result=json.loads(run(laser,'test',tests,'--json'))
    assert result['ok'] and result['passed']==vectors.count('pub fn test_aa_')>0
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    info.update(arms=result['arms'],tests=result['passed'],rejected=[])
    for row in Path('oracle/mutations.tsv').read_text().splitlines():
        name,old,new=row.split('\t')
        assert source().count(old)==1, row
        m=work/'mutant.lsrk'
        m.write_text(source().replace(old,new)+'\n'+vectors)
        res=json.loads(run(laser,'test',m,'--json',negative=True))
        assert not res['ok'] and res['passed']<result['passed']
        info['rejected'].append(name)

if __name__=='__main__':
    build()
    if sys.argv[1:]==['bench']:
        cwd=original()
        run('cargo','rustc',*cargo,'--release','--example','bench','--',
            '-Lnative='+str(work),'-lstatic=aa',cwd=cwd)
        print(run(work.parent/'release/examples/bench'),end='')
        sys.exit()
    replay()
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
