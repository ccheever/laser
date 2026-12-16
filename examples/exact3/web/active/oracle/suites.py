"""Exercise the original tests with an isolated publication directory each run."""
import json, os, platform, re, shlex, subprocess, sys, tempfile
from pathlib import Path

def summary(data,D,code,command):
    # Some fixture tests print the entire stdout of a nested test harness.
    # Count only the last result in each Cargo target.
    blocks=re.split(r'(?m)^(?=     Running |   Doc-tests )',data)
    totals=[0,0,0]
    errors=[]
    for block in blocks:
        results=list(re.finditer(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored.*$',block))
        if not results: continue
        last=results[-1]
        totals=[v+int(n) for v,n in zip(totals,last.groups())]
        if int(last[2]):
            start=block.find('\nfailures:\n')
            errors.append(block[start if start>=0 else 0:last.end()])
    item=dict(zip(('passed','failed','ignored'),totals))
    item.update(exit=code,command=command)
    if code or not totals[0] or errors:
        output='\n'.join(errors) or data[-3000:]
        item['failure']=output.replace(str(D),'$TMPDIR').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    return item

def recount(D):
    output=Path('integration.json')
    report=json.loads(output.read_text())
    for label,item in report['suites'].items():
        report['suites'][label]=summary((D/(label+'.log')).read_text(),D,item['exit'],item['command'])
    report['complete']=len(report['suites'])==5 and all('failure' not in x for x in report['suites'].values())
    output.write_text(json.dumps(report,indent=2)+'\n')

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
        item=summary(data,D,code,shlex.join(cmd).replace(str(Path('../oracle').resolve()),'../oracle'))
        totals=[item[k] for k in ('passed','failed','ignored')]
        result['suites'][label]=item
        output.write_text(json.dumps(result,indent=2)+'\n')
        print(label,code,totals,flush=True)
    suite('auth','exact-static-web','--lib','auth::tests')
    suite('assigned','exact-static-web','--test','account_admission','--test','reply_mount','--test','request_retirement_1247','--','--include-ignored')
    if full:
        suite('dependent','exact-web-routes-check')
        suite('web','exact-static-web')
        # Keep the complete mechanism matrix in the normal suite. Also
        # stress the exact two design pairs and their immediate predecessors.
        tests=tree/'web/tests'
        probe=tests/'active_design_probe.rs'
        original=(tests/'mechanism_matrix.rs').read_text()
        try:
            probe.write_text(original[:original.index('#[test]')]+Path('oracle/design-probe.rs').read_text())
            suite('probe','exact-static-web','--test','active_design_probe','--','--nocapture')
        finally:
            probe.unlink(missing_ok=True)
        match=re.search(r'comparisons (\d+) ',(D/'probe.log').read_text())
        assert match,'design probe did not run'
        result['suites']['probe']['comparisons']=int(match[1])
    result['complete']=full and all('failure' not in x for x in result['suites'].values())
    output.write_text(json.dumps(result,indent=2)+'\n')
    return result

if __name__=='__main__':
    D=Path(os.environ['TMPDIR'])
    result=run_suites(D,D/'tree',True,Path('integration.json'))
    sys.exit(0 if result['complete'] else 1)
