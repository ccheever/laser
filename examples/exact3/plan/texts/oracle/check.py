"""Build in lane scratch, with Rust as the independent source of answers."""
from pathlib import Path
import os, json, subprocess, platform, tempfile, struct, shlex, sys, hashlib, re
env=os.environ
root=Path(env['LANE_ROOT'])
src=Path(__file__).resolve().parents[1]
oracle=src/'oracle'
rust=root/'rust'
work=Path(tempfile.mkdtemp(dir=env['TMPDIR'], prefix='texts-'))
release=Path(env['CARGO_TARGET_DIR'])/'release'
laser=env['LASER']
pins=Path(env['KPORT'])
report=dict(host=platform.platform(),compiler_pin=(pins/'compiler-pin').read_text().strip(),
            exact3_pin=(pins/'exact3-pin').read_text().strip(),rungs={'1':[],'2':[],'3':[]},ok=False)
import shutil
if platform.system()=="Darwin":
    (work/"ar").symlink_to(shutil.which("llvm-ar"))
    env["PATH"]=str(work)+os.pathsep+env["PATH"]
print(work,flush=True)

def run(rung,*cmd,cwd=work,binary=False,negative=False):
    cmd=[str(x) for x in cmd]
    name=shlex.join(cmd).replace(str(work),'$WORK').replace(str(root),'$LANE_ROOT')
    print(name[:160],flush=True)
    record=dict(command=name,cwd=str(cwd).replace(str(work),'$WORK').replace(str(root),'$LANE_ROOT'))
    report['rungs'][str(rung)].append(record)
    result=subprocess.run(cmd,cwd=cwd,capture_output=True)
    log=(result.stdout+result.stderr).decode(errors='replace')
    (work/f'{rung}-{len(report["rungs"][str(rung)])}.log').write_text(log)
    record['exit']=result.returncode
    if negative:
        if result.returncode and 'FAIL test_plan_' in log:
            record['rejected']=True
            return
    elif not result.returncode:
        if '--json' in cmd:
            j=json.loads(result.stdout)
            assert j['ok']
            if 'test' in cmd:
                assert j['passed'] and not j['failed'] and set(j['arms'])=={'native-o3','native-asan-ubsan','pilot'}
                record.update(passed=j['passed'],arms=j['arms'])
            else:
                assert j['lean_certify_ok'] and j['verification_mode']=='lean4'
                record.update(approved=j['lean_approved_sites'],sites=j['lean_total_sites'],residual=len(j['lean_residuals']))
        if 'test result:' in log:
            rows=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
            assert rows
            record.update(passed=sum(int(a) for a,b in rows),ignored=sum(int(b) for a,b in rows))
        return result.stdout if binary else log
    record['failure']=log[-3000:]
    print(log[-3000:])
    raise RuntimeError(name)

def driver(name,*extra):
    dirs=sorted({p.parent for p in release.rglob('*.rlib')})
    run(2,env['PLAN_RUSTC'],'--edition=2021','-Copt-level=3','-Cpanic=abort','-Clto=fat',
        oracle/(name+'.rs'),'--extern',f'exact_plan={release}/libexact_plan.rlib',
        *['-Ldependency='+str(p) for p in dirs],*extra,'-o',name)

def vectors():
    driver('harvest')
    b=run(2,'./harvest',binary=True)
    (work/'vectors.bin').write_bytes(b)
    report['vectors_sha256']=hashlib.sha256(b).hexdigest()
    pos=0
    counts={}
    batches={}
    while pos<len(b):
        start=pos
        op=b[pos]
        pos+=1
        for _ in range(2):
            n=struct.unpack_from('<I',b,pos)[0]
            pos+=4+n
        counts[op]=counts.get(op,0)+1
        key=(op,(counts[op]-1)//24)
        batches[key]=batches.get(key,b'')+b[start:pos]
    for (op,k),block in sorted(batches.items()):
        data=''.join(f'\\x{x:02x}' for x in block)
        yield f'pub fn test_plan_texts_{op}_{k}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_texts_replay(b"{data}")\n'
    assert pos==len(b)
    report['vectors']=counts

def build(name,source):
    path=work/(name+'.lsrk')
    path.write_text(source)
    run(1,laser,'verify',path,'--lean','--json')
    run(1,laser,'build',path,'--release','--lean','--emit-abi',name+'abi','--static-lib','lib'+name+'.a')

def main():
    run(2,'cargo','build','--release','--offline','--locked','-p','exact-plan',cwd=rust)
    source=(src/'hour.lsrk').read_text()
    parts='../types ../entry ../reader ../writer vendor/base/002/text vendor/base/002/number hour common strings locales plural message audit api'.split()
    if len(sys.argv)==1:
        source='\n'.join((src/(s+'.lsrk')).read_text() for s in parts)
    build('texts',source)
    if sys.argv[1:]==['bench']:
        env['PLAN_BINDINGS']=str(work/'textsabi/texts.rs')
        driver('bench','-L.','-lstatic=texts')
        samples=run(2,'./bench')
        print(samples)
        (src/'bench.csv').write_text(samples)
        return
    tests=source+(oracle/'replay.lsrk').read_text()+'\n'.join(vectors())
    (work/'test.lsrk').write_text(tests)
    run(2,laser,'test','test.lsrk','--json')
    env['PLAN_BINDINGS']=str(work/'textsabi/texts.rs')
    run(2,env['PLAN_RUSTC'],'--edition=2021',oracle/'native.rs','-L.','-lstatic=texts','-o','native')
    print(run(2,'./native'))
    from mutations import changes
    for label,old,new in changes:
        path=work/(label+'.lsrk')
        assert tests.count(old)==1,(label,tests.count(old))
        path.write_text(tests.replace(old,new))
        run(2,laser,'test',path,negative=True)
    report['files']={'plan/src/strings.rs':2,'plan/src/i18n.rs':2}
    report['ok']=True

try:
    main()
finally:
    if len(sys.argv)==1: (src/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
