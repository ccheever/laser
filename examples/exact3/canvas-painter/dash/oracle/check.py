import json, os, platform, shlex, struct, subprocess, sys, tempfile
from pathlib import Path

env = os.environ
src = Path.cwd()
rust = Path(env['RUST_TREE']).resolve()
laser = env['LASER']
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = Path(tempfile.mkdtemp(prefix='dash.', dir=env['TMPDIR']))
print(work)
pins = Path(env.get('KPORT',work))
def pin(file, default):
    return (pins/file).read_text().strip() if (pins/file).exists() else default

evidence = dict(exact3_pin=pin('exact3-pin','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),
    compiler_pin=pin('compiler-pin','dc92ac9bdf9c69cb80b57c2959c232341494323a'),
    host=platform.platform(),rungs={'1':[], '2':[], '3':[]},ok=False)

def norm(s):
    for k,v in [(work,'$WORK'),(src,'$CRATE'),(rust,'$RUST_TREE'),(target,'$CARGO_TARGET_DIR'),(laser,'$LASER')]:
        s=s.replace(str(k),v)
    return s

def run(r,*args,cwd=work,refuse=False):
    cmd=list(map(str,args))
    entry=dict(command=norm(shlex.join(cmd)),cwd=norm(str(cwd)))
    if r: evidence['rungs'][str(r)].append(entry)
    print(entry['command'])
    p=subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    entry['exit']=p.returncode
    log=p.stdout
    (work/'last.log').write_text(log)
    if bool(p.returncode)!=refuse:
        print(log[-3000:])
        entry['failure']=norm(log[-3000:])
        raise RuntimeError(entry)
    if '--json' in cmd:
        j=json.loads(log)
        if 'passed' in j:
            assert sorted(j['arms'])==['native-asan-ubsan','native-o3','pilot']
            assert (j['failed']>0)==refuse and (refuse or j['passed']>0)
            entry.update(passed=j['passed'],failed=j['failed'],arms=j['arms'])
        else:
            assert j['lean_certify_ok'] and j['verification_mode']=='lean4'
            entry.update(sites=j['lean_total_sites'],approved=j['lean_approved_sites'],residual=len(j['lean_residuals']))
    return log

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def accept():
    run(2,'cargo','build','--release','--offline','--locked','-p','exact-canvas-painter-dash',cwd=rust)
    run(2,'rustc','--edition=2024',src/'oracle/accept.rs',*['-Ldependency='+str(d) for d in sorted({p.parent for p in (target/'release').rglob('*.rlib')})],'-Cpanic=abort',
        '--extern','exact_canvas_painter_dash='+str(target/'release/libexact_canvas_painter_dash.rlib'),'-o','accept')
    vectors=run(2,'./accept')
    path=src/'oracle/accept.txt'
    if not path.exists(): path.write_text(vectors)
    assert vectors==path.read_text()
    data=bytearray()
    for line in vectors.splitlines():
        status,*words=line.split()
        data.extend([int(status),len(words)])
        for w in words: data.extend(struct.pack('<Q',int(w,16)))
    evidence['accept_vectors']=len(vectors.splitlines())
    code=(src/'pattern.lsrk').read_text()
    (work/'pattern.lsrk').write_text(code)
    run(1,laser,'verify','pattern.lsrk','--lean','--json')
    test=code+'\nconst DASH_CASES: Slice[u8]='+literal(data)+'\n'+(src/'oracle/accept.lsrk').read_text()
    (work/'accept.lsrk').write_text(test)
    run(2,laser,'test','accept.lsrk','--json')
    for i,(before,after) in enumerate([('n>=0.0','n>0.0'),('src.len%2!=0','src.len%2==0'),('period>zero','period>=zero'),('0x7f800000','0x7fffffff')]):
        name=f'bad{i}.lsrk'
        assert test.count(before)==1
        (work/name).write_text(test.replace(before,after))
        run(2,laser,'test',name,'--json',refuse=True)

def core():
    parts=['vendor/gpu/painter/types','vendor/gpu/painter/path','types','cursor','pattern','measure']
    code='\n'.join((src/(p+'.lsrk')).read_text() for p in parts)
    (work/'dash.lsrk').write_text(code)
    run(1,laser,'verify','dash.lsrk','--lean','--json')
    run(1,laser,'build','dash.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libdash.a')
    return code

if __name__=='__main__':
    try:
        accept()
        core()
        evidence['ok']=True
    finally:
        (src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
