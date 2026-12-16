import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path
from replay import cases
import results
from outcome import outcome

env=os.environ
work=Path(env["TMPDIR"]).resolve()
laser=env["LASER"]
mode=sys.argv[1] if len(sys.argv)>1 else "check"
rust=Path(env.get('RUST_TREE','.')).resolve()
report=dict(compiler_pin=env["K_PIN"],rust_pin=env['EXACT3_PIN'],host=platform.platform(),failures=[])
stage=report['rung1']=dict(commands=[])
src=work/'webdata.lsrk'
def clean(s):
    s=s.replace(str(Path("..").resolve()),"$WEB")
    for name in ['LASER','TMPDIR','CARGO_TARGET_DIR','RUST_TREE','HOME']:
        if env.get(name):
            s=s.replace(env[name],'$'+name)
    return s


def run(*args, reject=False, **kwargs):
    command=clean(shlex.join(list(map(str,args))))
    stage['commands'].append(command)
    print(command[:155],flush=True)
    p=subprocess.run(args,capture_output=True,text=True,**kwargs)
    if p.returncode!=int(reject):
        log=clean(p.stderr+'\n'+p.stdout)
        path=work/('failed-command-'+str(len(stage['commands']))+'.log')
        path.write_text(log)
        print(log,file=sys.stderr,flush=True)
        raise RuntimeError(command+'\n'+clean(str(path))+'\n'+log)
    return p.stdout


def join():
    stage['vendor']=clean(run('python3','../../base/refresh.py','vendor/base')).splitlines()
    print(*stage['vendor'],sep='\n',flush=True)
    global src
    import assemble
    src=assemble.stage(work,stage)
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src.read_text())
    assert len(set(names))==len(names),[n for n in names if names.count(n)>1]
    stage['unique_declarations']=len(names)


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
    tests=cases().replace('\t','  ')
    path=src.parent/'replay.lsrk'
    code=src.read_text()
    path.write_text(code+'\n'+tests)
    raw=run(laser,'test',path,'--json','--native-timeout-ms','3600000')
    assert outcome(0,raw,path.read_text(),path)['result']=='SURVIVED'
    result=json.loads(raw)
    stage['test_report_version']=result['test_report_version']
    assert result['ok'] and result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert result['passed']==tests.count('pub fn test_web_')
    stage.update(passed=result['passed'],arms=result['arms'])
    print(result["passed"],result["arms"],flush=True)
    wasm=work/'replay.wasm'
    run(laser,'build',path,'--release','--lean','--target=wasm32','-o',wasm)
    stage['wasm32']=json.loads(run('node','oracle/wasm.mjs',wasm,str(result['passed'])))
    from check_runner import controls
    stage['runner_controls']=controls(work)
    if mode=='k': return
    from mutate import subset
    env['WEB_SHARED']=str(Path('..').resolve())
    code=subset('count.lsrk')
    path=work/'fault.lsrk'
    faults=[('canonical','src[at]==48','src[at]==49'),('max unit','unit>65535: return -1','unit>=65535: return -1'),
            ('unit visits','visits+=1\n\t\t\tlet pair','visits+=0\n\t\t\tlet pair'),
            ('query limit','length>16777216','length>=16777216'),
            ('m1','stop-at>1','stop-at>2'),
            ('m2','end-at<=suffix.len','end-at<suffix.len'),
            ('m3','pair&1023','pair&1022'),
            ('m4','bytes>16777216','bytes>=16777216'),
            ('m5','if pos!=sources.len: return 1','')]
    path.write_text(code)
    flags=['--json','--native-timeout-ms','3600000']
    control=outcome(0,run(laser,'test',path,*flags),code,path)
    assert control['result']=='SURVIVED'
    stage['control_passed']=control['passed']
    stage['refused']=[]
    stage['fault_tests']={}
    for label,a,b in faults:
        assert code.count(a)==1,a
        path.write_text(code.replace(a,b))
        raw=run(laser,'test',path,*flags,reject=True)
        r=outcome(1,raw,path.read_text(),path)
        if r['result']!='refused':
            raise RuntimeError(label+' did not yield a completed failing test: '+raw)
        stage['fault_tests'][label]=r['failed_tests']
        stage['refused'].append(label)


def harvest():
    run('python3','-B','oracle/harvest.py')
    results.vectors(work,stage,mode=='harvest')
    run('python3','-B','oracle/limits.py')
    run('python3','-B','oracle/bypass.py')
    results.native(work,stage)


def main():
    global stage
    assert mode in ['check','k','bench','harvest','vectors']
    report['rustc']=run('rustc','--version').strip()
    if mode!='k':
        assert report['rustc'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    build()
    stage=report['rung2']=dict(commands=[],archive_sha256=hashlib.sha256((work/'libwebdata.a').read_bytes()).hexdigest())
    if mode!='k': count()
    if mode in ['harvest','check']: harvest()
    if mode!='bench': replay()
    if mode=='check':
        import suite
        audit_cmd=['python3','-B','oracle/audit.py']
        stage['commands'].append(shlex.join(audit_cmd))
        stage=report['rung3']=dict(commands=[])
        # The slow mutation stage builds a Cargo example. Finish it
        # before installing the adapter into that scratch workspace.
        subprocess.run(['python3','-B','oracle/review.py'],check=True)
        subprocess.run(audit_cmd,check=True)
        results.audit(work,report)
        stock={'commands':[]}
        suite.suite(work/'stock',rust,run,clean,stock,stock=True)
        (work/'stock/suite.json').write_text(json.dumps(stock,indent=2)+'\n')
        suite.suite(work,rust,run,clean,stage)
        (work/'suite.json').write_text(json.dumps(stage,indent=2)+'\n')
        results.integration(work,report)
        if report['failures']: raise SystemExit(1)


try:
    main()
except Exception as exc:
    report['failures'].append(clean(repr(exc)))
    raise
finally:
    if mode in ['check','vectors']:
        (Path('evidence.json') if mode=='check' else work/'vectors.json').write_text(json.dumps(report,indent=2)+'\n')
