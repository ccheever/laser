import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path
from replay import cases

env=os.environ
work=Path(env["TMPDIR"]).resolve()
laser=env["LASER"]
mode=sys.argv[1] if len(sys.argv)>1 else "check"
rust=Path(env.get('RUST_TREE','.')).resolve()
report=dict(compiler_pin=env["K_PIN"],rust_pin=env['EXACT3_PIN'],host=platform.platform(),failures=[])
stage=report['rung1']=dict(commands=[])
src=work/'webdata.lsrk'
files=['count.lsrk','entry.lsrk','fold.lsrk','evaluate.lsrk','types_check.lsrk','protocol.lsrk']


def clean(s):
    for name in ['LASER','TMPDIR','CARGO_TARGET_DIR','RUST_TREE','HOME']:
        if env.get(name):
            s=s.replace(env[name],'$'+name)
    return s


def run(*args, reject=False, **kwargs):
    command=clean(shlex.join(list(map(str,args))))
    stage['commands'].append(command)
    print(command[:155],flush=True)
    p=subprocess.run(args,capture_output=True,text=True,**kwargs)
    if bool(p.returncode)!=reject:
        raise RuntimeError(command+'\n'+clean(p.stdout[:1400]+p.stdout[-500:]+p.stderr[-3000:]))
    return p.stdout


def join():
    run('python3','../../base/refresh.py','vendor/base')
    body='\n'.join(Path(f).read_text() for f in files)
    body=re.sub(r'^from .* import .*$', '',body,flags=re.M)
    paths=['vendor/base/'+f+'.lsrk' for f in ['fields','text','radix','number','pull','json']]+['vendor/plan/'+f+'.lsrk' for f in ['types','reader','layout','decode','sources']]+['../types.lsrk']
    joined='\n'.join(Path(p).read_text() for p in paths)+'\n'+body
    src.write_text(re.sub(r'^from .* import .*$', '',joined,flags=re.M))


def build():
    join()
    for target in ('native64','wasm32'):
        args=['--static-lib',work/'libwebdata.a','--emit-abi',work] if target=='native64' else ['--target=wasm32','-o',work/'webdata.wasm']
        r=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
        assert r['lean_certify_ok'] and r['ok'] and r['verification_mode']=='lean4'
        passed=r['lean_approved_sites']
        stage[target]=dict(approved=passed,residual=r['lean_total_sites']-passed)
        run(laser,'build',src,'--release','--lean',*args)


def count():
    app=(rust/'web/src/app_data.rs').read_text()
    (work/'count.rs').write_text(app[app.index('#[derive(Clone)]'):app.index('impl DataSource for Count')])
    exe=work/'oracle'
    run('rustc','--edition=2021','-O','oracle/count.rs','-o',exe,'-L',work,'-lstatic=webdata',
        env=dict(env,COUNT=str(work/'count.rs'),BINDINGS=str(work/'webdata.rs'),FIXTURE=str(rust/'apps/web-fixture/data/app.ts')))
    if mode=='bench':
        samples=[]
        for i in range(7):
            row={}
            for k in (['rust','k'] if i%2==0 else ['k','rust']):
                p=subprocess.Popen([exe,k],stdout=subprocess.PIPE)
                _,exitcode,usage=os.wait4(p.pid,0)
                p.returncode=os.waitstatus_to_exitcode(exitcode)
                assert p.returncode==0
                row[k]=dict(ns=int(p.stdout.read()),maxrss=usage.ru_maxrss)
            samples.append(row)
            print(row)
        Path('baseline.json').write_text(json.dumps(dict(report,workload='countLetters 512 ASCII bytes x 30000',samples=samples),indent=2)+'\n')
        return
    result=run(exe)
    out=Path('oracle/count.tsv')
    if mode=='harvest': out.write_text(result)
    assert out.read_text()==result
    stage['count_vectors']=len(result.splitlines())
    stage['generated_per_count_function']=int(run(exe,'fuzz'))
    assert stage['generated_per_count_function']>=1000000


def replay():
    tests=cases()
    path=work/'replay.lsrk'
    code=src.read_text()
    path.write_text(code+'\n'+tests)
    result=json.loads(run(laser,'test',path,'--json'))
    assert result['ok'] and result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert result['passed']==tests.count('pub fn test_web_')
    stage.update(passed=result['passed'],arms=result['arms'])
    print(result)
    faults=[('canonical','src[at]==48','src[at]==49'),('max unit','unit>65535: return -1','unit>=65535: return -1'),
            ('unit visits','visits+=1\n\t\t\tlet pair','visits+=0\n\t\t\tlet pair'),
            ('query limit','length>16777216','length>=16777216')]
    stage['refused']=[]
    for label,a,b in faults:
        assert code.count(a)==1,a
        path.write_text(code.replace(a,b)+'\n'+tests)
        r=json.loads(run(laser,'test',path,'--json',reject=True))
        assert r['failed'] and not r['ok']
        stage['refused'].append(label)


def main():
    global stage
    assert mode in ['check','k','bench','harvest','vectors']
    report['rustc']=run('rustc','--version').strip()
    if mode!='k':
        assert report['rustc'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    build()
    stage=report['rung2']=dict(commands=[])
    if mode!='k': count()
    if mode!='bench': replay()


try:
    main()
except Exception as exc:
    report['failures'].append(clean(repr(exc)))
    raise
finally:
    if mode in ['check','vectors']:
        Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
