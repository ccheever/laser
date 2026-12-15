from adapter.patch import prepare
from pathlib import Path
import os,re,subprocess, json,sys

def offline(cmd):
    if sys.platform=='darwin':
        cmd=['sandbox-exec','-p','(version 1)(allow default)(deny network-outbound)(deny network-inbound)']+cmd
    elif sys.platform.startswith('linux'):
        cmd=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())]+cmd
    return cmd

def suites(work,ref,run,full=False):
    label='reference' if ref else 'linked'
    tree=prepare(work,ref,run)
    (tree/'target').mkdir(exist_ok=True)
    trace=work/'capture.jsonl'
    env=dict(os.environ,NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    if ref:
        trace.write_text('')
        env['MUTATION_TRACE']=str(trace)
    tests=[('templates',['-p','exact-static-web','--lib','--','mutation::']),
           ('saves',['-p','exact-static-web','--test','collection','--test','saves'])]
    if full:
        tests=[('dependent',['-p','exact-web-routes-check']),('web',['-p','exact-static-web'])]
    results={}
    for key,opts in tests:
        cmd=['cargo','test','--offline','--locked','--no-fail-fast']+opts
        if full: cmd=offline(cmd)
        log=work/(label+'-'+key+'.log')
        print(' '.join(cmd),flush=True)
        with log.open('w') as out:
            rc=subprocess.run(cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT).returncode
        output=log.read_text()
        counts={k:sum(map(int,re.findall(r'test result: [^\n]*?(\d+) '+k,output))) for k in ['passed','failed','ignored']}
        results[key]=dict(counts,exit=rc,command=' '.join(cmd))
        print(key,results[key],flush=True)
        if rc or not counts['passed']:
            print(output[-2000:],flush=True)
            results[key]['failures']=re.findall(r'(?m)^test (.*) \.\.\. FAILED$',output)
            if 'error[E' in output: break
    (work/(label+('-full' if full else '')+'.json')).write_text(json.dumps(results))
    return results

if __name__=='__main__':
    data=suites(Path(os.environ['TMPDIR']),sys.argv[1]=='reference',lambda *a:subprocess.run(a,check=True),sys.argv[1]=='full')
    sys.exit(int(any(r['exit'] or not r['passed'] for r in data.values())))
