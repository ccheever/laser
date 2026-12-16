"""Reproducible driver shared by the seven small Exact3 crates."""
import json, os, platform, re, resource, shutil, subprocess, sys, tempfile
from pathlib import Path as P

here = P(__file__).resolve().parent
base = here.parents[2]
root = P.cwd()
cfg = json.loads((root/'oracle/config.json').read_text())
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
env = os.environ
laser = env['LASER']
target = P(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True,exist_ok=True)
rust = P(env.get('RUST_TREE',base.parents[2]/'rust')).resolve()
work = target/('probe-'+cfg['name'])
work.mkdir(exist_ok=True)
env.update(PROBE=str(work),TMPDIR=str(work),CARGO_PROFILE_RELEASE_LTO='false',CARGO_PROFILE_DEV_DEBUG='0',
           RUST_TREE=str(rust), BINDINGS=str(work/'abi/port.rs'), BENCH=str(here/"bench.rs"), PORT_DIR=str(root))
ev = dict(compiler=env['K_PIN'], exact3=env['EXACT3_PIN'], host=platform.platform(),
          rungs={'1':[],'2':[],'3':[]})
def clean(s):
    for a,b in [(laser,'laser'),(str(root),'.'),(str(work),'$WORK'),(str(rust),'$RUST_TREE'),
                (str(target),'$CARGO_TARGET_DIR'),(str(base),'$EXACT3_K')]:
        s=s.replace(a,b)
    return s
def run(level,*cmd,cwd=work,negative=False):
    args=list(map(str,cmd))
    title=clean(' '.join(args))
    print(title[:110],flush=True)
    p=subprocess.run(args,cwd=cwd,text=True,capture_output=True)
    row=dict(command=title,exit=p.returncode)
    ev['rungs'][str(level)].append(row)
    if negative:
        row['expected']='negative control'
    if bool(p.returncode)!=negative:
        row['error']=clean((p.stdout+p.stderr)[-2400:])
        raise SystemExit(row['error'] or title)
    counts=re.findall(r'^(?:test result: .*|matched .*|replayed .*|calls .*)$',p.stdout,re.M)
    if counts: row['results']=counts
    return p.stdout

def cargo(*args):
    return run(2,'cargo',args[0],'--locked','--offline',*args[1:],cwd=rust)

def libraries(*pkgs,release=True,extra=()):
    args=['--message-format=json']
    if release: args+=['--release']
    for pkg in pkgs: args+=['-p',pkg]
    records=list(map(json.loads,cargo('build',*args,*extra).splitlines()))
    libs={}
    dep=work/'deps'
    if dep.exists(): shutil.rmtree(dep)
    dep.mkdir()
    for a in records:
        for f in a.get('filenames',[]):
            if f.endswith(('.rlib','.dylib','.so')):
                if f.endswith('.rlib'): libs[a['target']['name']]=f
                link=dep/P(f).name
                if not link.exists(): link.symlink_to(f)
    return libs

def compile_rs(path,libs,names,output='compare',level=2,extra=()):
    flags=[]
    if any('/release/' in libs[n] for n in names): flags+=['-Cpanic=abort']
    for n in names: flags+=['--extern',n+'='+libs[n]]
    run(level,'rustc','--edition=2021','-O',path,'-L','dependency=deps','-L','native=.',
        '-lstatic=port',*flags,*extra,'-o',output)

def compare(libs,names,extra=(),path=None,filter_lines=None):
    compile_rs(path or root/'oracle/main.rs',libs,names,extra=extra)
    if mode=='bench':
        samples={}
        for arm in ['rust','k','paired']:
            # A separate process per arm gives a high water mark without compiler RSS.
            output=run(2,sys.executable,here/'measure.py',arm)
            print(output)
            samples[arm]=json.loads(output)
        (root/'bench.json').write_text(json.dumps(samples,indent=2)+'\n')
        return
    vectors=run(2,'./compare')
    if filter_lines: vectors=''.join(x for x in vectors.splitlines(True) if not x.startswith(filter_lines))
    path=root/'oracle/vectors.lsrk'
    if mode=='record': path.write_text(vectors)
    if vectors!=path.read_text():
        (work/'actual.lsrk').write_text(vectors)
        raise SystemExit('Oracle vectors changed, see '+str(work/'actual.lsrk'))
    ev['vectors']=vectors.count('pub fn test_')
    ev['comparison']=run(2,'./compare','compare').strip()
    env['SKIP_K']='1'
    try: run(2,'./compare','compare',negative=True)
    finally: del env['SKIP_K']

exec((here/'products.py').read_text(),globals())

def main():
    for f in (root/'vendor/base').glob('**/*.lsrk'):
        src=base/'base/snapshot/007'/f.relative_to(root/'vendor/base')
        assert src.read_bytes()==f.read_bytes(),f
        ev.setdefault('base',{})[f.name]='007'
    pre=''.join((root/(f+'.lsrk')).read_text().expandtabs(2)+'\n' for f in cfg.get('pre',[]))
    body=(root/'port.lsrk').read_text().expandtabs(2)
    (work/'port.lsrk').write_text(pre+body)
    v=json.loads(run(1,laser,'verify','port.lsrk','--lean','--json'))
    ev['lean']=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'])
    run(1,laser,'build','port.lsrk','--target=native64','--lean','--release','--emit-abi','abi','--static-lib','libport.a')
    wasm=['--target=wasm32','--lean','--release']
    run(1,laser,'build','port.lsrk',*wasm,'--wasm-export','laser_'+cfg['entry'],'-o','port.wasm')
    if mode=='k': return
    ev['rustc']=run(2,'rustc','--version',cwd=rust).strip()
    assert ev['rustc'].startswith('rustc 1.100.1 ')
    if mode=='live':
        exec((root/'oracle/live.py').read_text(),globals())
        return
    exec((root/'oracle/run.py').read_text(),globals())
    if mode=='bench': return
    vectors=(root/'oracle/vectors.lsrk').read_text()
    checks=(root/'oracle/checks.lsrk').read_text().expandtabs(2)+'\n'+vectors
    (work/'tests.lsrk').write_text(pre+body+checks)
    tests=json.loads(run(2,laser,'test','tests.lsrk','--json'))
    assert tests['ok'] and tests['passed'] and len(tests['arms'])==3
    ev['tests']={k:tests[k] for k in ('passed','failed','arms')}
    names=re.findall(r'^pub fn (test_\w+)\(',checks,re.M)
    flags=[x for n in names for x in ('--wasm-export','laser_'+n)]
    run(2,laser,'build','tests.lsrk',*wasm,*flags,'-o','tests.wasm')
    ev['wasm']=run(2,'node',here/'wasm.cjs',*names).strip()
    source=work/'mutations'
    source.mkdir(exist_ok=True)
    (source/'port.lsrk').write_text(body)
    (work/'pre').write_text(pre)
    (work/'checks').write_text(checks)
    cmd='cat "$PROBE/pre" port.lsrk "$PROBE/checks" > replay.lsrk && "$LASER" test replay.lsrk --json'
    ev['mutations']=clean(run(2,'kmutate',source/'port.lsrk','--root',source,'--max',cfg.get('max',3),
                              '--out','survivors.tsv','--run',cmd))
    print(ev['mutations'],flush=True)
    if not re.search(r' 0 timed out, 0 SURVIVED',ev['mutations']): raise SystemExit(ev['mutations'])
    if (root/'oracle/integrate.py').exists():
        exec((root/'oracle/integrate.py').read_text(),globals())
    ev['passed']=True

try:
    main()
finally:
    if mode in ('check','record'):
        (root/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
