import os, platform, subprocess, sys, json, re, shlex
from pathlib import Path

env = os.environ
root = Path.cwd()
d = Path(env['CARGO_TARGET_DIR']).resolve() / 'waits'
d.mkdir(exist_ok=True, parents=True)
env['OUT_DIR'] = env['TMPDIR'] = str(d)
laser = env['LASER']
commands = []
def run(*args, cwd=root):
    args = list(map(str,args))
    cmd = shlex.join(args)
    for var in ['LASER','OUT_DIR','RUST_TREE','CARGO_TARGET_DIR']:
        if var in env:
            cmd = cmd.replace(env[var], '$'+var)
    commands.append(cmd)
    print(cmd,flush=True)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if p.returncode:
        print(p.stdout[-3000:])
        sys.exit(p.returncode)
    return p.stdout

def join():
    parts = []
    for path in Path('sources.order').read_text().split():
        s=Path(path).read_text()
        if path.startswith('vendor/'):
            s=s.replace('@export_abi\n','')
            s=re.sub(r'^(  )+',lambda m:'\t'*(len(m[0])//2),s,flags=re.M)
        parts.append(re.sub('^from .*\n','',s,flags=re.M))
    return '\n'.join(parts)

def replay(lines):
    for i,line in enumerate(lines):
        e,a,p,w,h,tag,s=line.split('\t')
        yield f"""pub fn test_ses_revision_{i}() -> bool:
	var dst: FixedArray[u8,256]=fixed_new()
	let r=ses_wait_revisions(engine: {e}, applied: {a}, presented: {p}, wanted: {w}, hostless: {h}, edit dst: dst.as_mut_slice().take_mut({len(s)}))
	return r=={(int(tag)<<32)+len(s)} and dst.as_slice().eq_at(0,b"{s}")
"""

def main():
    rust = Path(env['RUST_TREE']).resolve()
    src = (rust/'session/src/condition.rs').read_text()
    (d/'reference.rs').write_text(src[src.index('pub fn presented('):src.index('#[cfg(test)]')])
    run('rustc','--edition=2021','oracle/harvest.rs','-o',d/'harvest')
    v=run(d/'harvest')
    path=Path('oracle/revisions.tsv')
    if 'record' in sys.argv: path.write_text(v)
    assert v==path.read_text() and v
    for f in Path('vendor/base').glob('*.lsrk'):
        snap=sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
        print(f,snap)
        assert f.read_bytes()==(snap/f.name).read_bytes()
    code=join()
    suite=d/'suite.lsrk'
    suite.write_text(Path('../types.lsrk').read_text()+'\n'+code+'\n'+'\n'.join(replay(v.splitlines())))
    facts=dict(exact3=env['EXACT3_PIN'],compiler=env['K_PIN'],host=platform.platform(),rustc=run('rustc','--version').strip())
    log=run(laser,'verify',suite,'--lean','--json')
    (d/'verify.json').write_text(log)
    verify=json.loads(log)
    assert verify['ok'] and verify['lean_certify_ok']
    facts['lean']={'approved':verify['lean_approved_sites'],'residual':verify['lean_total_sites']-verify['lean_approved_sites']}
    log=run(laser,'test',suite,'--json')
    (d/'test.json').write_text(log)
    tests=json.loads(log)
    assert tests['ok'] and tests['passed']==len(v.splitlines()) and len(tests['arms'])==3
    facts['tests']={k:tests[k] for k in ('arms','passed','failed','fuel_exhausted')}
    print(facts)
    facts.update(commands=commands,vectors=len(v.splitlines()))
    Path('evidence.json').write_text(json.dumps(facts,indent=2)+'\n')

if __name__=='__main__': main()
