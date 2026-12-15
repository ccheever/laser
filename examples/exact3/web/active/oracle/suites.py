"""Exercise the original tests with an isolated publication directory each run."""
import json, os, platform, re, shlex, subprocess, sys, tempfile
from pathlib import Path

def run_suites(D,tree,full,output):
    env=dict(os.environ,ACTIVE_DIR=str(D),RUST_TEST_THREADS='2',
             EXACT_REPLY_MOUNT_ORIGIN='https://active.example',
             EXACT_REPLY_MOUNT_DIR=tempfile.mkdtemp(dir=D,prefix='mount.'),
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    (tree/'target').mkdir(exist_ok=True)
    runner=(['sandbox-exec','-p','(version 1)(allow default)(deny network*)'] if sys.platform=='darwin'
            else [sys.executable,'-B',str(Path('../oracle/offline.py').resolve())])
    result=dict(host=platform.platform(),rust_pin=env['EXACT3_PIN'],compiler_pin=env['K_PIN'],
                rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),suites={})
    def suite(label,package,*args):
        cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args]
        log=D/(label+'.log')
        print(label,flush=True)
        with log.open('w') as f:
            code=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
        data=log.read_text()
        counts=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',data)
        totals=[sum(map(int,col)) for col in zip(*counts)] if counts else [0,0,0]
        item=dict(zip(('passed','failed','ignored'),totals))
        item.update(exit=code,command=shlex.join(cmd).replace(str(Path('../oracle').resolve()),'../oracle'))
        if code or not totals[0]:
            errors=re.findall(r'(?ms)^failures:\n.*?^test result: FAILED.*?$',data)
            item['failure']='\n'.join(errors) or data[-3000:]
            item['failure']=item['failure'].replace(str(D),'$TMPDIR').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
        result['suites'][label]=item
        output.write_text(json.dumps(result,indent=2)+'\n')
        print(label,code,totals,flush=True)
    suite('auth','exact-static-web','--lib','auth::tests')
    suite('assigned','exact-static-web','--test','account_admission','--test','reply_mount','--test','request_retirement_1247','--','--include-ignored')
    if full:
        suite('dependent','exact-web-routes-check')
        suite('web','exact-static-web')
    result['complete']=full and all('failure' not in x for x in result['suites'].values())
    output.write_text(json.dumps(result,indent=2)+'\n')
    return result

if __name__=='__main__':
    D=Path(os.environ['TMPDIR'])
    result=run_suites(D,D/'tree',True,Path('integration.json'))
    sys.exit(0 if result['complete'] else 1)
