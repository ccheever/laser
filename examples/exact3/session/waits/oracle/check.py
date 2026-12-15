import os, platform, subprocess, sys, json, re, shlex
from pathlib import Path

if __name__=='__main__': sys.modules['check']=sys.modules[__name__]
env = os.environ
env.update(CARGO_PROFILE_DEV_DEBUG='0', CARGO_NET_OFFLINE='true', CARGO_PROFILE_RELEASE_LTO='false')
root = Path.cwd()
d = Path(env['CARGO_TARGET_DIR']).resolve() / 'waits'
d.mkdir(exist_ok=True, parents=True)
env['OUT_DIR'] = env['TMPDIR'] = str(d)
laser = env['LASER']
commands = []
def run(*args, cwd=root, allow=False):
    args = list(map(str,args))
    cmd = (('cd '+str(cwd)+' && ') if cwd!=root else '')+shlex.join(args)
    for var in ['LASER','OUT_DIR','RUST_TREE','CARGO_TARGET_DIR']:
        if var in env:
            cmd = cmd.replace(env[var], '$'+var)
    commands.append(cmd)
    print(cmd,flush=True)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    run.code=p.returncode
    if p.returncode and not allow:
        print(p.stdout[-3000:])
        sys.exit(p.returncode)
    return p.stdout

def join(small=False):
    parts = []
    for path in Path('sources.order').read_text().split():
        if small and (path.startswith(("vendor/num/","vendor/observe/")) or Path(path).stem in ("pull","digest","json")): continue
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

def library():
    from shutil import copyfile
    copyfile('../types.lsrk',d/'types.lsrk')
    for f in Path('vendor/base').glob('*.lsrk'):
        assert f.read_bytes()==(Path('../../base/snapshot/006')/f.name).read_bytes()
    code=(d/'types.lsrk').read_text()+'\n'+join()
    (d/'waits.lsrk').write_text(code)
    log=run(laser,'build',d/'waits.lsrk','--release','--lean','--emit-abi',d,'--static-lib',d/'libwaits.a')
    return re.search(r'\d+/\d+ CheckIr sites approved by Lean, \d+ residual',log)[0]

def reference_source(rust):
    src=(rust/'session/src/condition.rs').read_text()
    (d/'reference.rs').write_text(src[src.index('pub fn presented('):src.index('#[cfg(test)]')])

def bench():
    run('rustc','--edition=2021','-O','oracle/bench.rs','-Lnative='+str(d),'-lstatic=waits','-o',d/'bench')
    log=run(d/'bench')
    print(log)
    (d/'samples.csv').write_text(log)
